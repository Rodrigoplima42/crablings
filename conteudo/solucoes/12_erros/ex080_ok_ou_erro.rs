// Exercício 80: Avisando que deu errado
//
// Uma função que devolve Result embrulha a resposta: Ok(valor) quando dá certo
// e Err(motivo) quando não dá.

fn dividir(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err("divisão por zero".to_string());
    }
    Ok(a / b)
}

fn main() {
    teste::igual!(dividir(10, 2), Ok(5));
    teste::igual!(dividir(1, 0), Err("divisão por zero".to_string()));
}
