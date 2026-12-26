// Exercício 95: O que é público
//
// Um módulo, criado com mod, agrupa código. O que está dentro é privado: só
// pode ser usado de fora se tiver pub na frente.

mod cozinha {
    pub fn preparar(prato: &str) -> String {
        format!("{prato} no ponto")
    }
}

fn main() {
    teste::igual!(cozinha::preparar("arroz"), "arroz no ponto");
}
