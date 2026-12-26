// Exercício 73: O match não esquece ninguém
//
// Com um enum, o match confere se todas as opções foram tratadas. Se alguém
// criar uma opção nova, o Rust aponta todos os lugares que faltam mudar.

enum Semaforo {
    Verde,
    Amarelo,
    Vermelho,
}

fn acao(luz: Semaforo) -> &'static str {
    match luz {
        Semaforo::Verde => "siga",
        Semaforo::Amarelo => "atenção",
        Semaforo::Vermelho => "pare",
    }
}

fn main() {
    teste::igual!(acao(Semaforo::Verde), "siga");
    teste::igual!(acao(Semaforo::Amarelo), "atenção");
    teste::igual!(acao(Semaforo::Vermelho), "pare");
}
