// Exercício 10: Constantes
//
// Uma constante nunca muda, nem com mut. Ela pode ficar fora das funções, seu
// nome é escrito em maiúsculas e o tipo é obrigatório.

const LIMITE: i32 = 100;

fn main() {
    teste::igual!(LIMITE, 100);
}
