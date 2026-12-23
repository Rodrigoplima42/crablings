// Exercício 7: O que pode mudar
//
// Em Rust, uma variável não muda depois de criada, a não ser que você avise.
// O aviso é a palavra mut, de "mutável", logo depois do let.
//
// Saída esperada:
//   Pontos: 0
//   Pontos: 10

fn main() {
    let mut pontos = 0;
    println!("Pontos: {pontos}");
    pontos = 10;
    println!("Pontos: {pontos}");
}
