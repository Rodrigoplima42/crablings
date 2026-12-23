// Exercício 41: Emprestando para mudar
//
// Um & só deixa olhar. Para a função poder mudar o valor, o empréstimo é feito
// com &mut, tanto no parâmetro quanto na chamada. E a variável precisa ter
// sido criada com mut.

fn gritar(texto: &mut String) {
    texto.push('!');
}

fn main() {
    let mut frase = String::from("Gol");
    gritar(&mut frase);
    teste::igual!(frase, "Gol!");
}
