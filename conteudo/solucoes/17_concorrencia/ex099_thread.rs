// Exercício 99: Duas coisas ao mesmo tempo
//
// O thread::spawn roda uma closure em paralelo com o resto do programa. Como
// ela pode durar mais que a função que a criou, não pode só emprestar o que
// está em volta: com move antes das barras, ela passa a ser a dona.
//
// O join espera a thread acabar e entrega o que ela devolveu.

use std::thread;

fn main() {
    let numeros = vec![1, 2, 3];
    let tarefa = thread::spawn(move || numeros.iter().sum::<i32>());
    let total = tarefa.join().unwrap();
    teste::igual!(total, 6);
}
