<p align="center">
  <img src="assets/logo.svg" width="180" alt="Calçada da cidade com lambe-lambes, stencil de estrela e faixa de pedestres">
</p>

<h1 align="center">ARA 893 — Arte Urbana</h1>

<p align="center"><em>A cidade é a galeria — e a calçada, a moldura.</em></p>

<p align="center">
  <img src="assets/demo.gif" width="820" alt="Rua vista da calçada com lambes colados, stencil e faixa de pedestres">
</p>

<p align="center">
  <img src="assets/print.png" width="820" alt="Interface do ARA 893: parede com lambes, calçada com juntas, stencil de estrela e folha de planejamento">
</p>

O **Arte Urbana** planeja intervenções criativas na cidade **100% na sua
máquina**: monta o percurso com mapa SVG (quarteirões, tracejado e pinos),
calcula distância e tempo de caminhada, escolhe materiais efêmeros de um
catálogo com resíduo por unidade e dias para sumir, estima pegada e alcance
por grama e confere ética e permissões — material não reversível zera o item
"sem dano". Tudo em Rust só com a biblioteca padrão, sem crates, sem nuvem,
sem conta, sem telemetria.

É o agente **893** da família ARA, na leva **8xx Criação & Mídia**, rodando
local em `127.0.0.1:8930`.

## A demonstração

`./bin/ara893 demo` roda a intervenção de exemplo, determinística e offline:
lambe biodegradável em 5 pontos, percurso de 3,04 km, 216 g de material e
nota de ética/permissões 92/100.

<p align="center">
  <img src="assets/grafico.svg" width="820" alt="Gráfico gerado pelo próprio código do ARA 893">
</p>

## Como rodar

```sh
./bin/ara893 demo       # demonstração determinística offline
./bin/ara893 --version
make test               # testes
make check              # testes + demo + gráfico com diff + exemplo
make serve              # interface web em http://127.0.0.1:8930
```

O comando principal aceita um JSON de intervenção (veja
`exemplo/intervencao.json`) e devolve percurso, materiais, pegada e a
checagem de ética/permissões.

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara893","porta":8930}`
- `GET /api/demo` → resultado da demonstração
- `POST /api/...` → planejamento da intervenção enviada em JSON

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1`, nenhum dado sai da
sua máquina e não há dependências externas. Intervenção em espaço público
pede permissão de quem cuida do lugar — o agente ajuda a planejar, a
autorização é com a cidade.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
