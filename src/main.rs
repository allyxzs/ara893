//! CLI do ARA 893: demo, plano, mapa, grafico, serve, --version.
use ara893::grafico::grafico_svg;
use ara893::nucleo::*;
use ara893::web;

const USO: &str = "ARA 893 Arte Urbana\nuso:\n  ara893 demo                          intervenção de demonstração (determinística, offline)\n  ara893 plano exemplo/intervencao.json  plano a partir de um JSON\n  ara893 mapa [saida.svg]              mapa SVG do percurso da demo\n  ara893 grafico [saida.svg]           gráfico de resíduo por material\n  ara893 serve                         página local em 127.0.0.1:8930\n  ara893 --version";

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let cmd = argv.first().map(|s| s.as_str()).unwrap_or("");
    let resto = &argv[1.min(argv.len())..];
    let resultado: Result<(), String> = (|| {
        match cmd {
            "" | "-h" | "--help" | "ajuda" => println!("{USO}"),
            "--version" => println!("ara893 {}", env!("CARGO_PKG_VERSION")),
            "demo" => {
                let iv = demo();
                println!("{}", texto_plano(&iv, &planejar(&iv)?));
            }
            "plano" => {
                let arq = resto.first().ok_or("informe o arquivo JSON da intervenção")?;
                let json = std::fs::read_to_string(arq)
                    .map_err(|e| format!("não li {arq}: {e}"))?;
                let iv = intervencao_de_json(&json)?;
                println!("{}", texto_plano(&iv, &planejar(&iv)?));
            }
            "mapa" => {
                let svg = mapa_svg(&demo());
                match resto.first() {
                    Some(dest) => {
                        std::fs::write(dest, format!("{svg}\n"))
                            .map_err(|e| e.to_string())?;
                        println!("mapa gravado em {dest}");
                    }
                    None => println!("{svg}"),
                }
            }
            "grafico" => {
                let dest = resto.first().map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
                std::fs::write(dest, grafico_svg()).map_err(|e| e.to_string())?;
                println!("gráfico gravado em {dest}");
            }
            "serve" => web::serve().map_err(|e| e.to_string())?,
            outro => return Err(format!("comando desconhecido: {outro}\n{USO}")),
        }
        Ok(())
    })();
    if let Err(e) = resultado {
        eprintln!("erro: {e}");
        std::process::exit(1);
    }
}
