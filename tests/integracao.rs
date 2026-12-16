use ara893::grafico::grafico_svg;
use ara893::nucleo::*;
use std::io::{Read, Write};
use std::net::TcpListener;

#[test]
fn distancia_soma_trechos() {
    let pts = vec![
        Ponto { nome: "A".into(), x_km: 0.0, y_km: 0.0 },
        Ponto { nome: "B".into(), x_km: 3.0, y_km: 4.0 },
        Ponto { nome: "C".into(), x_km: 3.0, y_km: 4.0 },
    ];
    assert!((distancia_km(&pts) - 5.0).abs() < 1e-9);
}

#[test]
fn demo_pegada_e_nota() {
    let iv = demo();
    let p = planejar(&iv).unwrap();
    assert_eq!(p.residuo_total_g, 216.0); // 24 lambes × 9 g
    assert_eq!(p.material.dias_para_sumir, 21);
    assert_eq!(p.nota_etica, 92); // falta só o registro (peso 1 de 12)
    assert!(p.veredito.contains("liberada"));
    assert!(p.alcance_por_grama.unwrap() > 4.0);
}

#[test]
fn sem_autorizacao_bloqueia() {
    let mut iv = demo();
    iv.permissoes = ETICA.iter()
        .map(|(c, _, _)| (c.to_string(), *c != "autorizacao_local")).collect();
    let p = planejar(&iv).unwrap();
    assert!(p.veredito.contains("não intervenha ainda"));
    assert_eq!(p.criticos_faltando.len(), 1);
}

#[test]
fn material_nao_reversivel_zera_sem_dano() {
    let mut iv = demo();
    iv.material = "stencil tinta à base de água".into();
    let p = planejar(&iv).unwrap();
    assert!(p.faltantes.iter().any(|f| f.contains("reversível")));
    assert!(!p.criticos_faltando.is_empty());
}

#[test]
fn material_zero_residuo() {
    let mut iv = demo();
    iv.material = "projeção de luz".into();
    let p = planejar(&iv).unwrap();
    assert_eq!(p.residuo_total_g, 0.0);
    assert!(p.alcance_por_grama.is_none());
}

#[test]
fn validacoes() {
    let mut iv = demo();
    iv.pontos.truncate(1);
    assert!(planejar(&iv).is_err());
    let mut iv = demo();
    iv.material = "spray permanente".into();
    assert!(planejar(&iv).is_err());
}

#[test]
fn mapa_tem_pinos_e_distancia() {
    let svg = mapa_svg(&demo());
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("Ponte Velha"));
    assert!(svg.contains("5 pontos"));
    assert!(svg.contains("stroke-dasharray"));
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("resíduo por material"));
}

#[test]
fn json_do_exemplo() {
    let json = std::fs::read_to_string("exemplo/intervencao.json").unwrap();
    let iv = intervencao_de_json(&json).unwrap();
    assert_eq!(iv.pontos.len(), 5);
    assert_eq!(iv.unidades, 24);
    let p = planejar(&iv).unwrap();
    assert_eq!(p.nota_etica, 92);
    assert!(plano_json(&iv, &p).contains("\"agente\":\"ara893\""));
}

fn http(porta: u16, req: &str) -> String {
    let mut s = std::net::TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    let mut resp = String::new();
    s.read_to_string(&mut resp).unwrap();
    resp
}

#[test]
fn servidor_health_demo_post_pagina() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || ara893::web::servir_em(listener));

    let health = http(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara893\""));
    assert!(health.contains("\"porta\":8930"));

    let demo_resp = http(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo_resp.contains("Lambe do rio"));

    let pagina = http(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("ARTE"));
    assert!(pagina.contains("faixa"));

    let corpo = std::fs::read_to_string("exemplo/intervencao.json").unwrap();
    let req = format!("POST /api/plano HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                      corpo.len(), corpo);
    let resp = http(porta, &req);
    assert!(resp.contains("200 OK"));
    assert!(resp.contains("nota_etica"));
}
