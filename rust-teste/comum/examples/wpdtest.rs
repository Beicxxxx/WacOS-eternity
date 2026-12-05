//! Teste manual do suporte MTP/WPD: lista aparelhos e o conteudo da raiz de cada um.
//! cargo run -p wacos-comum --example wpdtest
use comum::wpd;

fn main() {
    let dispositivos = wpd::listar_dispositivos();
    if dispositivos.is_empty() {
        println!("nenhum aparelho MTP encontrado");
        return;
    }
    println!("{} aparelho(s):", dispositivos.len());
    for d in &dispositivos {
        println!("  id: {}", d.id);
        println!("  nome: {}", d.nome);
    }

    for d in &dispositivos {
        let etiqueta = if d.nome.is_empty() { d.id.as_str() } else { d.nome.as_str() };
        match wpd::listar_pasta(&d.id, "DEVICE") {
            Ok(objetos) => {
                println!("raiz de {etiqueta}: {} objeto(s)", objetos.len());
                for o in objetos.iter().take(20) {
                    println!(
                        "  {} [{}] id={} {} bytes",
                        if o.pasta { "pasta  " } else { "arquivo" },
                        o.nome,
                        o.id,
                        o.tamanho
                    );
                }
            }
            Err(e) => println!("raiz de {etiqueta}: falhou ({e})"),
        }
    }
}
