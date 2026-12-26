// Exercício 80: O perigo do unwrap
//
// O unwrap abre um Option ou um Result e derruba o programa se não houver um
// valor dentro. Quando dá para seguir em frente, use unwrap_or, que recebe um
// valor reserva.

fn ler_idade(texto: &str) -> i32 {
    texto.parse().unwrap_or(0)
}

fn main() {
    teste::igual!(ler_idade("41"), 41);
    teste::igual!(ler_idade("não digo"), 0);
}
