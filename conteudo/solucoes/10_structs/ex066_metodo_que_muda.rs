// Exercício 66: Métodos que mudam o valor
//
// Com &self, o método só olha. Para mudar um campo, ele precisa de &mut self.

struct Conta {
    saldo: i32,
}

impl Conta {
    fn depositar(&mut self, valor: i32) {
        self.saldo += valor;
    }
}

fn main() {
    let mut conta = Conta { saldo: 50 };
    conta.depositar(30);
    teste::igual!(conta.saldo, 80);
}
