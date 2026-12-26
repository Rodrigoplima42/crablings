// Exercício 40: Onde ficam as letras
//
// Um texto que cresce não tem tamanho fixo. Por isso o String se divide: as
// letras ficam em outra área da memória, o heap, e na pilha fica só a parte
// fixa, que diz onde elas estão e quantas são.
//
// O size_of conta só a parte da pilha: 24 bytes, em um computador de 64 bits.
// O método len conta os bytes das letras.
//
// Saída esperada:
//   siri: 24 na pilha, 4 no heap
//   siri-azul: 24 na pilha, 9 no heap

fn main() {
    let pilha = size_of::<String>();
    let mut bicho = String::from("siri");
    println!("{bicho}: {pilha} na pilha, {} no heap", bicho.len());
    bicho.push_str("-azul");
    println!("{bicho}: {pilha} na pilha, {} no heap", bicho.len());
}
