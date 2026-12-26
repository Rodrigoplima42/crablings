// Exercício 63: Contando com um mapa
//
// Os colchetes só leem um mapa. Para mudar, use entry(chave).or_insert(valor):
// ele cria o par se ainda não existir e devolve uma referência ao valor, que
// você muda com o asterisco.
//
// O split_whitespace separa um texto em palavras.

use std::collections::HashMap;

fn main() {
    let mut vezes: HashMap<&str, i32> = HashMap::new();
    for palavra in "sim não sim sim".split_whitespace() {
        *vezes.entry(palavra).or_insert(0) += 1;
    }
    teste::igual!(vezes["sim"], 3);
    teste::igual!(vezes["não"], 1);
}
