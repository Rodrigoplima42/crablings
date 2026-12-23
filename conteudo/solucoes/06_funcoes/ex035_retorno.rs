// Exercício 35: Devolvendo um valor
//
// O tipo do que a função devolve vem depois de uma seta, ->. O valor é a
// última expressão, sem ponto e vírgula e sem precisar de return.

fn dobro(numero: i32) -> i32 {
    numero * 2
}

fn main() {
    teste::igual!(dobro(4), 8);
}
