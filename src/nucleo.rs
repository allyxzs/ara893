//! Núcleo do ARA 893 — Arte Urbana.
//!
//! Planeja uma intervenção efêmera na cidade: percurso com mapa SVG,
//! material que some sem deixar rastro, pegada (resíduo e tempo para sumir),
//! permissões e ética do espaço público. Só biblioteca padrão.

pub const PORTA: u16 = 8930;
pub const DATA_REFERENCIA: &str = "2026-12-16";

#[derive(Clone, Debug, PartialEq)]
pub struct Material {
    pub nome: &'static str,
    pub residuo_g_unidade: f64, // gramas de resíduo por unidade aplicada
    pub dias_para_sumir: u32,   // com chuva/sol típicos, sem remoção ativa
    pub reversivel: bool,
    pub nota: &'static str,
}

pub const MATERIAIS: &[Material] = &[
    Material { nome: "giz de calçada", residuo_g_unidade: 2.0, dias_para_sumir: 3,
               reversivel: true, nota: "some com a primeira chuva" },
    Material { nome: "lambe biodegradável", residuo_g_unidade: 9.0, dias_para_sumir: 21,
               reversivel: true, nota: "papel reciclado + cola de amido" },
    Material { nome: "stencil tinta à base de água", residuo_g_unidade: 14.0, dias_para_sumir: 90,
               reversivel: false, nota: "sai com lavagem, mas dura meses" },
    Material { nome: "fita de papel", residuo_g_unidade: 4.0, dias_para_sumir: 1,
               reversivel: true, nota: "retira no fim do dia, sem marca" },
    Material { nome: "barbante e tecido", residuo_g_unidade: 0.0, dias_para_sumir: 0,
               reversivel: true, nota: "leva tudo embora ao desmontar" },
    Material { nome: "projeção de luz", residuo_g_unidade: 0.0, dias_para_sumir: 0,
               reversivel: true, nota: "zero resíduo; precisa de tomada/bateria" },
];

pub const ETICA: &[(&str, &str, u32)] = &[
    ("autorizacao_local", "Autorização de quem cuida do local (prefeitura, condomínio, comércio)", 3),
    ("sem_dano", "Material reversível, sem dano a fachada, mobiliário ou vegetação", 3),
    ("passagem_livre", "Passagem de pedestres e acessibilidade livres o tempo todo", 2),
    ("sem_publicidade", "Sem publicidade disfarçada nem venda no local", 1),
    ("retirada_combinada", "Retirada/limpeza combinada com data e responsável", 2),
    ("registro_respeitoso", "Registro fotográfico sem expor rosto de quem não consentiu", 1),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Ponto {
    pub nome: String,
    pub x_km: f64,
    pub y_km: f64,
}

#[derive(Clone, Debug)]
pub struct Intervencao {
    pub titulo: String,
    pub material: String,
    pub unidades: u32,       // lambes, desenhos de giz, trechos de fita...
    pub duracao_h: f64,
    pub publico_estimado: u32,
    pub pontos: Vec<Ponto>,
    pub permissoes: Vec<(String, bool)>,
}

pub fn material(nome: &str) -> Result<&'static Material, String> {
    let chave = nome.trim().to_lowercase();
    MATERIAIS.iter().find(|m| m.nome == chave).ok_or_else(|| {
        format!("material fora do catálogo: {nome:?} (opções: {})",
                MATERIAIS.iter().map(|m| m.nome).collect::<Vec<_>>().join(", "))
    })
}

/// Distância total do percurso (soma dos trechos entre pontos, em km).
pub fn distancia_km(pontos: &[Ponto]) -> f64 {
    pontos.windows(2).map(|p| {
        let dx = p[1].x_km - p[0].x_km;
        let dy = p[1].y_km - p[0].y_km;
        (dx * dx + dy * dy).sqrt()
    }).sum()
}

#[derive(Clone, Debug)]
pub struct Plano {
    pub titulo: String,
    pub material: &'static Material,
    pub unidades: u32,
    pub distancia_km: f64,
    pub tempo_caminhada_min: f64,
    pub residuo_total_g: f64,
    pub nota_etica: u32,
    pub faltantes: Vec<String>,
    pub criticos_faltando: Vec<String>,
    pub veredito: String,
    pub alcance_por_grama: Option<f64>,
}

pub fn planejar(iv: &Intervencao) -> Result<Plano, String> {
    if iv.pontos.len() < 2 {
        return Err("o percurso precisa de ao menos 2 pontos".into());
    }
    if iv.unidades == 0 {
        return Err("unidades precisa ser maior que zero".into());
    }
    if !(iv.duracao_h > 0.0) || iv.duracao_h > 72.0 {
        return Err("duracao_h entre 0 e 72".into());
    }
    let mat = material(&iv.material)?;
    let dist = distancia_km(&iv.pontos);
    let residuo = mat.residuo_g_unidade * iv.unidades as f64;
    let total: u32 = ETICA.iter().map(|e| e.2).sum();
    let mut pontos = 0u32;
    let mut faltantes = Vec::new();
    let mut criticos = Vec::new();
    for (chave, rotulo, peso) in ETICA {
        let ok = iv.permissoes.iter().any(|(c, v)| c == chave && *v);
        // material não reversível zera o item "sem dano" mesmo se marcado
        let ok = ok && !(*chave == "sem_dano" && !mat.reversivel);
        if ok {
            pontos += peso;
        } else {
            faltantes.push(rotulo.to_string());
            if *peso >= 3 {
                criticos.push(rotulo.to_string());
            }
        }
    }
    let nota = (100.0 * pontos as f64 / total as f64).round() as u32;
    let veredito = if !criticos.is_empty() {
        "não intervenha ainda: falta item crítico de permissão/ética".to_string()
    } else if nota >= 80 {
        "intervenção liberada: efêmera, autorizada e registrada".to_string()
    } else if nota >= 50 {
        "quase lá: feche os itens restantes antes da data".to_string()
    } else {
        "cedo demais: resolva permissão e ética antes de produzir material".to_string()
    };
    Ok(Plano {
        titulo: iv.titulo.clone(),
        material: mat,
        unidades: iv.unidades,
        distancia_km: dist,
        tempo_caminhada_min: dist / 4.5 * 60.0, // passo de passeio: 4,5 km/h
        residuo_total_g: residuo,
        nota_etica: nota,
        faltantes,
        criticos_faltando: criticos,
        veredito,
        alcance_por_grama: if residuo > 0.0 {
            Some(iv.publico_estimado as f64 / residuo)
        } else { None },
    })
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Mapa SVG do percurso: quarteirões, rua, linha tracejada e pinos numerados.
pub fn mapa_svg(iv: &Intervencao) -> String {
    let (w, h) = (960.0, 600.0);
    let (minx, maxx) = iv.pontos.iter().fold((f64::MAX, f64::MIN),
        |(a, b), p| (a.min(p.x_km), b.max(p.x_km)));
    let (miny, maxy) = iv.pontos.iter().fold((f64::MAX, f64::MIN),
        |(a, b), p| (a.min(p.y_km), b.max(p.y_km)));
    let sx = if maxx > minx { 800.0 / (maxx - minx) } else { 1.0 };
    let sy = if maxy > miny { 440.0 / (maxy - miny) } else { 1.0 };
    let s = sx.min(sy);
    let px = |p: &Ponto| (80.0 + (p.x_km - minx) * s, 520.0 - (p.y_km - miny) * s);
    let mut quarteiroes = String::new();
    for gx in 0..8 {
        for gy in 0..5 {
            let x = 40 + gx * 115;
            let y = 60 + gy * 105;
            quarteiroes.push_str(&format!(
                "<rect x=\"{x}\" y=\"{y}\" width=\"92\" height=\"82\" rx=\"6\" fill=\"#ddd6c4\"/>"));
        }
    }
    let linha: Vec<String> = iv.pontos.iter()
        .map(|p| { let (x, y) = px(p); format!("{x:.0},{y:.0}") }).collect();
    let mut pinos = String::new();
    for (i, p) in iv.pontos.iter().enumerate() {
        let (x, y) = px(p);
        pinos.push_str(&format!(
            "<circle cx=\"{x:.0}\" cy=\"{y:.0}\" r=\"17\" fill=\"#d94f30\" stroke=\"#26241f\" stroke-width=\"3\"/>\
             <text x=\"{x:.0}\" y=\"{:.0}\" font-family=\"Arial\" font-size=\"17\" font-weight=\"bold\" \
             text-anchor=\"middle\" fill=\"#fff\">{}</text>\
             <text x=\"{x:.0}\" y=\"{:.0}\" font-family=\"monospace\" font-size=\"15\" \
             text-anchor=\"middle\" fill=\"#26241f\">{}</text>",
            y + 6.0, i + 1, y + 40.0, esc(&p.nome)));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\
         <rect width=\"{w}\" height=\"{h}\" fill=\"#efe9dc\"/>{quarteiroes}\
         <polyline points=\"{}\" fill=\"none\" stroke=\"#d94f30\" stroke-width=\"5\" \
         stroke-dasharray=\"14 10\" stroke-linecap=\"round\"/>{pinos}\
         <text x=\"40\" y=\"42\" font-family=\"Arial\" font-size=\"25\" font-weight=\"bold\" \
         fill=\"#26241f\">ARA 893 · percurso: {}</text>\
         <text x=\"920\" y=\"578\" font-family=\"monospace\" font-size=\"15\" text-anchor=\"end\" \
         fill=\"#55503f\">{:.2} km · {} pontos</text></svg>",
        linha.join(" "), esc(&iv.titulo), distancia_km(&iv.pontos), iv.pontos.len())
}

pub fn demo() -> Intervencao {
    Intervencao {
        titulo: "Lambe do rio que passava aqui".into(),
        material: "lambe biodegradável".into(),
        unidades: 24,
        duracao_h: 6.0,
        publico_estimado: 900,
        pontos: vec![
            Ponto { nome: "Praça da Matriz".into(), x_km: 0.0, y_km: 0.0 },
            Ponto { nome: "Mercado Municipal".into(), x_km: 0.6, y_km: 0.3 },
            Ponto { nome: "Ponte Velha".into(), x_km: 1.4, y_km: 0.5 },
            Ponto { nome: "Beco das Flores".into(), x_km: 1.9, y_km: 1.1 },
            Ponto { nome: "Praça da Matriz".into(), x_km: 2.2, y_km: 1.8 },
        ],
        permissoes: ETICA.iter()
            .map(|(c, _, _)| (c.to_string(), *c != "registro_respeitoso")).collect(),
    }
}

pub fn texto_plano(iv: &Intervencao, p: &Plano) -> String {
    let mut s = format!(
        "ARA 893 Arte Urbana — “{}” ({DATA_REFERENCIA})\n\
         material: {} ({} unidades) · {}\n\
         percurso: {} pontos · {:.2} km · ~{:.0} min de caminhada\n\
         duração da intervenção: {:.1} h · público estimado: {}\n\
         pegada: {:.0} g de resíduo · some em ~{} dia(s) sem remoção ativa\n\
         ética/permissão: {}/100 — {}\n",
        p.titulo, p.material.nome, p.unidades, p.material.nota,
        iv.pontos.len(), p.distancia_km, p.tempo_caminhada_min,
        iv.duracao_h, iv.publico_estimado,
        p.residuo_total_g, p.material.dias_para_sumir,
        p.nota_etica, p.veredito);
    if let Some(a) = p.alcance_por_grama {
        s.push_str(&format!("alcance: {a:.1} pessoas por grama de resíduo\n"));
    }
    for f in &p.faltantes {
        s.push_str(&format!("  falta: {f}\n"));
    }
    s.trim_end().to_string()
}

// ---- JSON mínimo (só o formato do exemplo/API; sem crates) ----

fn campo_str(json: &str, chave: &str) -> Option<String> {
    let marca = format!("\"{chave}\"");
    let i = json.find(&marca)? + marca.len();
    let resto = json[i..].trim_start().strip_prefix(':')?.trim_start();
    let resto = resto.strip_prefix('"')?;
    let mut saida = String::new();
    let mut chars = resto.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(saida),
            '\\' => match chars.next() {
                Some('n') => saida.push('\n'),
                Some('t') => saida.push('\t'),
                Some(outro) => saida.push(outro),
                None => return None,
            },
            _ => saida.push(c),
        }
    }
    None
}

fn campo_num(json: &str, chave: &str) -> Option<f64> {
    let marca = format!("\"{chave}\"");
    let i = json.find(&marca)? + marca.len();
    let resto = json[i..].trim_start().strip_prefix(':')?.trim_start();
    let fim = resto.find(|c: char| !(c.is_ascii_digit() || ".-+eE".contains(c)))
        .unwrap_or(resto.len());
    resto[..fim].parse().ok()
}

fn campo_bool(json: &str, chave: &str) -> bool {
    let marca = format!("\"{chave}\"");
    match json.find(&marca) {
        Some(i) => json[i + marca.len()..].trim_start()
            .strip_prefix(':').map(|r| r.trim_start().starts_with("true"))
            .unwrap_or(false),
        None => false,
    }
}

pub fn intervencao_de_json(json: &str) -> Result<Intervencao, String> {
    let mut pontos = Vec::new();
    if let Some(i) = json.find("\"pontos\"") {
        let trecho = &json[i..];
        let fim = trecho.find(']').unwrap_or(trecho.len());
        let mut resto = &trecho[..fim];
        while let Some(a) = resto.find('{') {
            let obj = &resto[a..];
            let b = obj.find('}').unwrap_or(obj.len());
            let obj = &obj[..b];
            if let (Some(nome), Some(x), Some(y)) =
                (campo_str(obj, "nome"), campo_num(obj, "x"), campo_num(obj, "y")) {
                pontos.push(Ponto { nome, x_km: x, y_km: y });
            }
            resto = &resto[a + b..];
            if resto.is_empty() { break; }
        }
    }
    let iv = Intervencao {
        titulo: campo_str(json, "titulo").unwrap_or_else(|| "Intervenção sem título".into()),
        material: campo_str(json, "material").unwrap_or_else(|| "giz de calçada".into()),
        unidades: campo_num(json, "unidades").unwrap_or(10.0) as u32,
        duracao_h: campo_num(json, "duracao_h").unwrap_or(4.0),
        publico_estimado: campo_num(json, "publico_estimado").unwrap_or(0.0) as u32,
        pontos,
        permissoes: ETICA.iter()
            .map(|(c, _, _)| (c.to_string(), campo_bool(json, c))).collect(),
    };
    planejar(&iv)?; // valida cedo, com a mesma mensagem do núcleo
    Ok(iv)
}

pub fn esc_json(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

pub fn plano_json(iv: &Intervencao, p: &Plano) -> String {
    let faltantes: Vec<String> = p.faltantes.iter()
        .map(|f| format!("\"{}\"", esc_json(f))).collect();
    format!(
        "{{\"agente\":\"ara893\",\"titulo\":\"{}\",\"material\":\"{}\",\"unidades\":{},\
         \"distancia_km\":{:.3},\"tempo_caminhada_min\":{:.1},\"residuo_total_g\":{:.1},\
         \"dias_para_sumir\":{},\"nota_etica\":{},\"veredito\":\"{}\",\
         \"faltantes\":[{}],\"mapa_svg\":\"{}\",\"texto\":\"{}\"}}",
        esc_json(&p.titulo), p.material.nome, p.unidades, p.distancia_km,
        p.tempo_caminhada_min, p.residuo_total_g, p.material.dias_para_sumir,
        p.nota_etica, esc_json(&p.veredito), faltantes.join(","),
        esc_json(&mapa_svg(iv)), esc_json(&texto_plano(iv, p)))
}
