// Exercício 34: Passando valores
//
// Quem chama a função precisa passar um valor para cada parâmetro, na mesma
// ordem em que eles foram criados.
//
// Saída esperada:
//   Bolo: 12 reais

fn main() {
    etiqueta("Bolo", 12);
}

fn etiqueta(produto: &str, preco: i32) {
    println!("{produto}: {preco} reais");
}
