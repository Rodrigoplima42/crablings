// Exercício 49: Quanto tempo a referência vale
//
// Esta função devolve uma das duas referências que recebeu, e o Rust precisa
// saber por quanto tempo o resultado vale. Quem diz isso é um nome com
// apóstrofo, como 'a, declarado entre < > depois do nome da função:
//
//   fn exemplo<'a>(x: &'a str, y: &'a str) -> &'a str
//
// Lê-se: "o resultado vale enquanto os dois parâmetros valerem". Isso não muda
// quanto as coisas duram, só explica ao Rust a relação entre elas.

fn mais_longo<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    teste::igual!(mais_longo("sol", "estrela"), "estrela");
}
