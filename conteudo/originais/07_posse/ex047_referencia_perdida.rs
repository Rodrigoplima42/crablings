// Exercício 47: Uma referência para nada
//
// O que uma função cria some quando ela termina. Por isso, ela não pode
// devolver uma referência a algo que é dela. Para que o valor sobreviva, ela
// devolve o próprio valor, passando a posse a quem chamou.

fn criar_apelido() -> &String {
    let apelido = String::from("Zé");
    &apelido
}

fn main() {
    teste::igual!(criar_apelido(), "Zé");
}
