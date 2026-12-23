// Exercício 27: Enquanto
//
// O while repete enquanto a condição for verdadeira. Alguma coisa dentro do
// bloco precisa mudar a condição, ou ele nunca para.
//
// Saída esperada:
//   3
//   2
//   1
//   Já!

fn main() {
    let mut faltam = 3;
    while faltam > 0 {
        println!("{faltam}");
        faltam -= 1;
    }
    println!("Já!");
}
