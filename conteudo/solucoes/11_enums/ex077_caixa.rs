// Exercício 77: Um tipo dentro dele mesmo
//
// Uma tarefa pode ter outra depois dela, que pode ter outra... O Rust precisa
// saber o tamanho de cada tipo, e esse não teria fim.
//
// O Box guarda um valor em outro lugar da memória e fica só com o endereço,
// que tem sempre o mesmo tamanho. Ele é criado com Box::new(valor).

struct Tarefa {
    nome: String,
    proxima: Option<Box<Tarefa>>,
}

fn main() {
    let ultima = Tarefa {
        nome: "secar".to_string(),
        proxima: None,
    };
    let primeira = Tarefa {
        nome: "lavar".to_string(),
        proxima: Some(Box::new(ultima)),
    };
    teste::igual!(primeira.nome, "lavar");
    teste::igual!(primeira.proxima.unwrap().nome, "secar");
}
