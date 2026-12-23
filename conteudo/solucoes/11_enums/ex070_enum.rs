// Exercício 70: Uma entre várias opções
//
// Um enum é um tipo cujo valor é uma entre as opções listadas. Cada opção é
// escrita com o nome do tipo na frente: Tipo::Opcao.

#[derive(Debug, PartialEq)]
enum Direcao {
    Norte,
    Sul,
}

fn main() {
    let caminho = Direcao::Sul;
    teste::igual!(caminho, Direcao::Sul);
    teste::igual!(caminho == Direcao::Norte, false);
}
