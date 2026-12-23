// Exercício 43: Olhar e mudar ao mesmo tempo
//
// Enquanto alguém está olhando um valor, ninguém pode mudá-lo. Um empréstimo
// dura até a última vez em que é usado.
//
// Aqui, basta mudar a ordem das linhas.
//
// Saída esperada:
//   Lista: pão
//   Lista: pão, leite

fn main() {
    let mut lista = String::from("pão");
    let olhando = &lista;
    lista.push_str(", leite");
    println!("Lista: {olhando}");
    println!("Lista: {lista}");
}
