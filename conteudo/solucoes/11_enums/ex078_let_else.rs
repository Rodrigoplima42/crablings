// Exercício 78: Ou tem, ou vai embora
//
// O let com else abre um Option e, se ele estiver vazio, roda o bloco do else,
// que precisa sair da função. Assim, o resto do código segue sem recuo.

fn saudacao(nome: Option<&str>) -> String {
    let Some(nome) = nome else {
        return "Olá, visitante!".to_string();
    };
    format!("Olá, {nome}!")
}

fn main() {
    teste::igual!(saudacao(Some("Caio")), "Olá, Caio!");
    teste::igual!(saudacao(None), "Olá, visitante!");
}
