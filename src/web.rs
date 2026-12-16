//! Servidor local do ARA 893 — só 127.0.0.1, só biblioteca padrão.
//! A página é a rua vista da calçada: parede com lambes, calçada em
//! perspectiva, stencil no chão e a faixa de pedestres embaixo.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use crate::nucleo::*;

fn pagina() -> String {
    let materiais: String = MATERIAIS.iter().map(|m| {
        let sel = if m.nome == "lambe biodegradável" { " selected" } else { "" };
        format!("<option value=\"{}\"{}>{} — {}</option>", m.nome, sel, m.nome, m.nota)
    }).collect();
    let etica: String = ETICA.iter().map(|(c, r, _)| {
        let chk = if *c != "registro_respeitoso" { " checked" } else { "" };
        format!("<label class=\"item\"><input type=\"checkbox\" name=\"perm\" value=\"{c}\"{chk}> {r}</label>")
    }).collect();
    format!(r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 893 · Arte Urbana</title>
<style>
*{{box-sizing:border-box}}body{{margin:0;font-family:Verdana,Geneva,sans-serif;background:#3c3a36;color:#26241f}}
.parede{{position:relative;background:linear-gradient(#cbbfa5,#b3a284);padding:26px 4vw 8px;overflow:hidden}}
.parede h1{{margin:6px 0 0;font-family:'Arial Black',Arial,sans-serif;font-size:clamp(38px,7.5vw,84px);
 color:#26241f;letter-spacing:1px}}
.parede h1 b{{color:#d94f30}}
.slogan{{font-family:'Courier New',monospace;font-weight:bold;background:#f7f3e7;display:inline-block;
 padding:5px 12px;transform:rotate(-1.2deg);box-shadow:3px 3px 0 #0007;margin:10px 0 18px}}
.lambe{{position:absolute;background:#f7f3e7;border:1px solid #0003;box-shadow:2px 3px 0 #0004;
 font-family:'Courier New',monospace;font-size:12px;padding:10px;width:128px;text-align:center}}
.lambe b{{display:block;font-size:17px;margin-bottom:4px}}
.calcada{{background:linear-gradient(#a8a294,#8f8a7e);padding:26px 4vw 0;position:relative}}
.calcada:before{{content:"";position:absolute;inset:0;background:
 repeating-linear-gradient(90deg,transparent 0 148px,#0003 148px 151px),
 repeating-linear-gradient(0deg,transparent 0 64px,#0002 64px 66px)}}
.stencil{{position:relative;text-align:center;font-size:44px;color:#f2c14e;
 text-shadow:2px 2px 0 #26241f;margin-bottom:14px}}
.folha{{position:relative;background:#f7f3e7;max-width:1060px;margin:auto;padding:22px 26px;
 box-shadow:6px 6px 0 #0006;transform:rotate(.4deg)}}
.folha h2{{font-family:'Courier New',monospace;margin:4px 0 14px}}
.grade{{display:grid;grid-template-columns:repeat(auto-fit,minmax(250px,1fr));gap:18px}}
label.campo{{display:block;font-size:13px;font-weight:bold;margin-bottom:12px}}
input,select,textarea{{width:100%;padding:9px;margin-top:5px;border:2px solid #26241f;background:#fff;font:inherit}}
textarea{{font-family:'Courier New',monospace;font-size:13px}}
.item{{display:block;font-size:13px;margin:7px 0;cursor:pointer}}
button{{background:#d94f30;color:#fff;border:3px solid #26241f;box-shadow:4px 4px 0 #26241f;
 font:inherit;font-weight:bold;padding:12px 22px;cursor:pointer;margin-top:14px}}
button:active{{transform:translate(3px,3px);box-shadow:1px 1px 0 #26241f}}
#saida{{white-space:pre-wrap;font-family:'Courier New',monospace;background:#26241f;color:#ffd9a8;
 padding:16px;margin-top:18px;display:none}}
#mapa{{margin-top:18px}}#mapa svg{{width:100%;height:auto;border:3px solid #26241f}}
.faixa{{height:74px;margin-top:34px;background:repeating-linear-gradient(90deg,#e8e4da 0 90px,#3c3a36 90px 170px)}}
.rodape{{text-align:center;color:#efe9dc;font-family:'Courier New',monospace;padding:14px;font-size:13px}}
</style></head><body>
<header class="parede">
<div class="lambe" style="right:4vw;top:22px;transform:rotate(3deg)"><b>RIO VIVO</b>lambe biodegradável<br>cola de amido</div>
<div class="lambe" style="right:calc(4vw + 150px);top:64px;transform:rotate(-4deg)"><b>GIZ!</b>some na chuva</div>
<h1>ARTE <b>URBANA</b></h1>
<p class="slogan">ARA 893 · intervenção efêmera, autorizada e sem rastro</p></header>
<main class="calcada">
<div class="stencil" aria-hidden="true">★ ★ ★</div>
<section class="folha"><h2>folha de intervenção (colada com cola de amido)</h2>
<div class="grade">
<div>
<label class="campo">Título <input type="text" id="titulo" value="Lambe do rio que passava aqui"></label>
<label class="campo">Material <select id="material">{materiais}</select></label>
<label class="campo">Unidades <input type="number" id="unidades" value="24" min="1"></label>
<label class="campo">Duração (h) <input type="number" id="duracao" value="6" step="0.5" min="0.5"></label>
<label class="campo">Público estimado <input type="number" id="publico" value="900" min="0"></label>
</div>
<div><label class="campo">Pontos do percurso (nome, x km, y km — um por linha)
<textarea id="pontos" rows="7">Praça da Matriz, 0, 0
Mercado Municipal, 0.6, 0.3
Ponte Velha, 1.4, 0.5
Beco das Flores, 1.9, 1.1
Praça da Matriz, 2.2, 1.8</textarea></label></div>
<div><strong style="font-size:13px">Permissões e ética</strong>
<div style="margin-top:6px">{etica}</div></div>
</div>
<button id="planejar">Planejar a intervenção</button>
<div id="saida"></div><div id="mapa"></div>
</section>
<div class="faixa" aria-hidden="true"></div></main>
<footer class="rodape">local e privado · 127.0.0.1:8930 · nenhum dado sai desta máquina</footer>
<script>
const $=id=>document.getElementById(id);
async function planejar(){{
 const pontos=$('pontos').value.trim().split('\n').map(l=>{{const p=l.split(',');
  return {{nome:p[0].trim(),x:+p[1],y:+p[2]}}}});
 const perm={{}};document.querySelectorAll('input[name=perm]').forEach(e=>perm[e.value]=e.checked);
 const r=await fetch('/api/plano',{{method:'POST',headers:{{'Content-Type':'application/json'}},
  body:JSON.stringify({{titulo:$('titulo').value,material:$('material').value,
   unidades:+$('unidades').value,duracao_h:+$('duracao').value,
   publico_estimado:+$('publico').value,pontos,permissoes:perm}})}});
 const p=await r.json(),s=$('saida');s.style.display='block';
 if(!r.ok){{s.textContent='erro: '+(p.erro||r.status);return}}
 s.textContent=p.texto;$('mapa').innerHTML=p.mapa_svg;
}}
$('planejar').addEventListener('click',planejar);planejar();
</script></body></html>"##)
}

fn responder(stream: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}; charset=utf-8\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len());
    let _ = stream.write_all(resp.as_bytes());
}

fn tratar(mut stream: TcpStream) {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    let mut cabecalho_fim = None;
    loop {
        match stream.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                if cabecalho_fim.is_none() {
                    if let Some(pos) = buf.windows(4).position(|j| j == b"\r\n\r\n") {
                        cabecalho_fim = Some(pos + 4);
                    }
                }
                if let Some(fim) = cabecalho_fim {
                    let cab = String::from_utf8_lossy(&buf[..fim]).to_lowercase();
                    let esperado: usize = cab.lines()
                        .find_map(|l| l.strip_prefix("content-length:"))
                        .and_then(|v| v.trim().parse().ok()).unwrap_or(0);
                    if buf.len() - fim >= esperado { break; }
                }
                if buf.len() > 1_000_000 { break; }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buf).to_string();
    let mut partes = texto.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let rota = linha.next().unwrap_or("/");
    match (metodo, rota) {
        ("GET", "/api/health") => responder(&mut stream, "200 OK", "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara893\",\"porta\":{PORTA},\"versao\":\"{}\"}}",
                     env!("CARGO_PKG_VERSION"))),
        ("GET", "/api/demo") => {
            let iv = demo();
            match planejar(&iv) {
                Ok(p) => responder(&mut stream, "200 OK", "application/json", &plano_json(&iv, &p)),
                Err(e) => responder(&mut stream, "500 Internal Server Error", "application/json",
                                     &format!("{{\"erro\":\"{}\"}}", esc_json(&e))),
            }
        }
        ("POST", "/api/plano") => match intervencao_de_json(corpo)
            .and_then(|iv| planejar(&iv).map(|p| plano_json(&iv, &p))) {
            Ok(j) => responder(&mut stream, "200 OK", "application/json", &j),
            Err(e) => responder(&mut stream, "400 Bad Request", "application/json",
                                 &format!("{{\"erro\":\"{}\"}}", esc_json(&e))),
        },
        ("GET", "/") | ("GET", "/index.html") =>
            responder(&mut stream, "200 OK", "text/html", &pagina()),
        _ => responder(&mut stream, "404 Not Found", "application/json",
                       "{\"erro\":\"rota não encontrada\"}"),
    }
}

pub fn servir_em(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || tratar(s));
        }
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 893 Arte Urbana em http://127.0.0.1:{PORTA} (Ctrl+C para parar)");
    servir_em(listener);
    Ok(())
}
