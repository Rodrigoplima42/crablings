// Exercício 101: Um de cada vez
//
// Um Mutex protege um valor usado por várias threads: lock espera a vez e
// empresta o valor. Para que todas sejam donas dele, é preciso contar os
// donos. O Rc não serve entre threads; quem serve é o Arc, usado do mesmo
// jeito.

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let visitas = Arc::new(Mutex::new(0));
    let mut tarefas = Vec::new();
    for _ in 0..4 {
        let visitas = Arc::clone(&visitas);
        tarefas.push(thread::spawn(move || {
            for _ in 0..100 {
                *visitas.lock().unwrap() += 1;
            }
        }));
    }
    for tarefa in tarefas {
        tarefa.join().unwrap();
    }
    teste::igual!(*visitas.lock().unwrap(), 400);
}
