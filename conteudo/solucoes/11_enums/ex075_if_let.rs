// Exercício 75: Quando só um caso importa
//
// Se só interessa o caso em que há um valor, o if let é mais curto que um
// match. Ele testa se o valor combina com o padrão e, se combinar, dá nome ao
// que está dentro.
//
// Saída esperada:
//   Apelido: Juca

fn main() {
    let apelido = Some("Juca");
    if let Some(nome) = apelido {
        println!("Apelido: {nome}");
    }
}
