// Exercício 79: Não ignore um erro
//
// Uma função que pode falhar devolve um Result: Ok com o valor ou Err com o
// erro. Ignorar um Result quase sempre é um engano, e aqui isso reprova.
//
// Quando só o erro interessa, use: if let Err(erro) = ...
//
// Saída esperada:
//   Erro: sem nome

fn salvar(nome: &str) -> Result<(), String> {
    if nome.is_empty() {
        return Err("sem nome".to_string());
    }
    Ok(())
}

fn main() {
    if let Err(erro) = salvar("") {
        println!("Erro: {erro}");
    }
}
