// Exercício 39: O tamanho de cada um
//
// As variáveis de uma função ficam em uma área da memória chamada pilha. Para
// caber nela, cada tipo tem um tamanho fixo, que o Rust sabe antes de rodar.
//
// size_of diz quantos bytes um tipo ocupa. O tipo vai entre ::< e >.
//
// Saída esperada:
//   Um i32 ocupa 4 bytes
//   Uma dupla de i32 ocupa 8 bytes

fn main() {
    let numero = size_of::<i32>();
    let dupla = size_of::<(i32, i32)>();
    println!("Um i32 ocupa {numero} bytes");
    println!("Uma dupla de i32 ocupa {dupla} bytes");
}
