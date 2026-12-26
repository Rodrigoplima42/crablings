// Exercício 64: Sem repetição
//
// Um HashSet guarda valores sem repetir. Para passar de uma coleção a outra, o
// into_iter percorre os itens e o collect os junta no tipo que a variável
// pede.

use std::collections::HashSet;

fn main() {
    let sorteados = vec![5, 8, 5, 2, 8];
    let unicos: HashSet<i32> = sorteados.into_iter().collect();
    teste::igual!(unicos.len(), 3);
    teste::igual!(unicos.contains(&2), true);
}
