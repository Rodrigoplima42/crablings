// Exercício 51: Juntando textos
//
// Dois &str não se somam. O format! monta um texto novo do mesmo jeito que o
// println!, só que devolve um String em vez de mostrar na tela.

fn main() {
    let nome = "Ana";
    let sobrenome = "Souza";
    let completo = format!("{nome} {sobrenome}");
    teste::igual!(completo, "Ana Souza");
}
