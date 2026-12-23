// Exercício 44: Só um pode mudar por vez
//
// Só pode existir um empréstimo &mut de cada valor por vez. Assim, duas partes
// do programa nunca mudam a mesma coisa sem saber uma da outra.
//
// As chaves criam um bloco, e o que nasce nele acaba nele. Mas nem é preciso
// usá-las: basta terminar de usar o primeiro antes de criar o segundo.

fn main() {
    let mut saldo = 100;
    let ana = &mut saldo;
    let bia = &mut saldo;
    *ana += 50;
    *bia -= 30;
    teste::igual!(saldo, 120);
}
