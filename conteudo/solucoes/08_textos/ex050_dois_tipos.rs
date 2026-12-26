// Exercício 50: Os dois tipos de texto
//
// Há dois tipos de texto. O &str é emprestado e não muda: é o que você escreve
// entre aspas. O String tem dono e pode crescer.
//
// Para fazer de um &str um String, use .to_string() ou String::from.

fn main() {
    let mut nome: String = "Ana".to_string();
    nome.push_str(" Clara");
    teste::igual!(nome, "Ana Clara");
}
