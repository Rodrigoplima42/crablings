// Exercício 31: De trás para a frente
//
// Um intervalo só anda para a frente: 3..1 é vazio, e não dá erro nenhum. Para
// ir ao contrário, escreva-o na ordem normal, entre parênteses, e chame rev:
//
//   (1..=9).rev()
//
// Saída esperada:
//   3
//   2
//   1

fn main() {
    for numero in (1..=3).rev() {
        println!("{numero}");
    }
}
