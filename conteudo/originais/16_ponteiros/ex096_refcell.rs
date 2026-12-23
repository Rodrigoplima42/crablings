// Exercício 96: Empréstimos conferidos na hora
//
// O RefCell deixa mudar um valor sem que a variável seja mut. As regras são as
// mesmas, mas conferidas com o programa rodando: pedir borrow_mut enquanto
// outro empréstimo está em uso derruba o programa.
//
// Um empréstimo guardado em uma variável dura até o fim do bloco dela.

use std::cell::RefCell;

fn main() {
    let placar = RefCell::new(vec![1, 2]);

    let olhando = placar.borrow();
    let quantos = olhando.len();
    placar.borrow_mut().push(3);

    teste::igual!(quantos, 2);
    teste::igual!(placar.borrow().len(), 3);
}
