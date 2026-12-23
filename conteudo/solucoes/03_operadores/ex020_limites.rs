// Exercício 20: Até onde um número vai
//
// Cada tipo inteiro tem um tamanho. O u8 vai de 0 a 255, o u16 vai de 0 a
// 65535, e o i32 passa de 2 bilhões, para mais e para menos. Os que começam
// com u não aceitam negativos.
//
// Se a conta não couber, o Rust não a faz: ele reclama.

fn main() {
    let manha: u16 = 200;
    let tarde: u16 = 100;
    let visitas = manha + tarde;
    teste::igual!(visitas, 300);
}
