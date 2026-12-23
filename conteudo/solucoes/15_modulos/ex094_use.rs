// Exercício 94: Encurtando o caminho
//
// O nome completo de algo que está em um módulo inclui o caminho até ele, com
// ::. O use traz o nome para perto, e dali em diante ele basta sozinho.

use loja::estoque::contar;

mod loja {
    pub mod estoque {
        pub fn contar(caixas: u32) -> u32 {
            caixas * 12
        }
    }
}

fn main() {
    teste::igual!(contar(2), 24);
}
