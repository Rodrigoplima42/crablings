//! A verificação usada pelos exercícios.

use std::fmt::Debug;

/// Confere se o valor obtido é o esperado. O primeiro que não for encerra o programa.
///
/// É uma macro, e não uma função, para saber como o valor foi escrito no exercício:
/// `teste::igual!(dobro(4), 8)` se descreve sozinho como "dobro(4)".
#[macro_export]
macro_rules! igual {
    ($obtido:expr, $esperado:expr $(,)?) => {
        match (&$obtido, &$esperado) {
            (obtido, esperado) => {
                $crate::conferir(*obtido == *esperado, stringify!($obtido), obtido, esperado)
            }
        }
    };
}

#[doc(hidden)]
pub fn conferir(certo: bool, descricao: &str, obtido: &dyn Debug, esperado: &dyn Debug) {
    if certo {
        println!("✓ {descricao}");
        return;
    }
    println!("✗ {descricao}");
    println!("    esperado: {esperado:?}");
    println!("    obtido:   {obtido:?}");
    std::process::exit(1);
}
