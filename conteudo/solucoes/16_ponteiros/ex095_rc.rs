// Exercício 95: Mais de um dono
//
// Às vezes, um valor precisa mesmo de vários donos. O Rc guarda o valor e
// conta quantos são. O Rc::clone não copia o valor: cria mais um dono. O valor
// só some quando não resta nenhum.

use std::rc::Rc;

fn main() {
    let casa = Rc::new(String::from("Rua das Flores, 10"));
    let ana = Rc::clone(&casa);
    let bia = Rc::clone(&casa);
    teste::igual!(ana, bia);
    teste::igual!(Rc::strong_count(&casa), 3);
}
