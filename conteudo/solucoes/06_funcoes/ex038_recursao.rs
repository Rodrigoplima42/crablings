// Exercício 38: Uma função que chama a si mesma
//
// Uma função pode chamar a si mesma com um problema menor. Ela precisa de um
// caso em que não chama mais, ou nunca termina.
//
// O fatorial de 4 é 4 x 3 x 2 x 1, e o de 0 é 1.

fn fatorial(numero: u32) -> u32 {
    if numero == 0 {
        return 1;
    }
    numero * fatorial(numero - 1)
}

fn main() {
    teste::igual!(fatorial(4), 24);
    teste::igual!(fatorial(0), 1);
}
