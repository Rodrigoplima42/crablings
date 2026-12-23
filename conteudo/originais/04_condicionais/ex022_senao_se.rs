// Exercício 22: Senão, se
//
// Com else if dá para testar várias condições. O Rust vai de cima para baixo e
// para na primeira que for verdadeira, então a ordem importa.
//
// Saída esperada:
//   Ótimo

fn main() {
    let nota = 9;
    if nota >= 5 {
        println!("Passou");
    } else if nota >= 9 {
        println!("Ótimo");
    } else {
        println!("Estude mais");
    }
}
