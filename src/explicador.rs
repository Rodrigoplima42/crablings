//! O que cada erro do Rust quer dizer, em português.

use crate::executor::{Resultado, Situacao};

const NAO_TERMINA: &str = "\
O programa não parou sozinho e precisei encerrá-lo. Procure um laço que nunca acaba. Com
threads, pode ser uma delas esperando por algo que nunca chega.";

/// O código do erro, um pedaço da mensagem e a explicação. Vale a primeira linha que combinar, então as
/// mais específicas vêm antes. Um código ou um pedaço vazio combina com qualquer um.
const EXPLICACOES: &[(&str, &str, &str)] = &[
    // Escrita: o Rust nem chegou a entender o programa.
    ("E0765", "", "Um texto foi aberto com aspas e nunca foi fechado."),
    ("E0762", "", "Uma aspa simples foi aberta e nunca foi fechada. Um char é uma letra só, como 'a'."),
    ("E0758", "", "Um comentário aberto com /* nunca foi fechado com */"),
    (
        "",
        "character literal may only contain one",
        "Entre aspas simples só cabe uma letra. Para um texto, use aspas duplas.",
    ),
    ("", "empty character literal", "Entre aspas simples precisa haver uma letra."),
    (
        "",
        "unclosed delimiter",
        "Uma chave, um parêntese ou um colchete foi aberto e nunca foi fechado. Confira os pares.",
    ),
    (
        "",
        "mismatched closing delimiter",
        "O que está sendo fechado aqui não é o que foi aberto por último. Confira os pares.",
    ),
    ("", "unexpected closing delimiter", "Há algo sendo fechado aqui que nunca foi aberto."),
    (
        "",
        "is not a logical operator",
        "O Rust não usa palavras para juntar condições: \"e\" é escrito && e \"ou\" é escrito ||",
    ),
    ("", "unexpected token `||` in pattern", "Em um match, as opções de um mesmo caso são separadas por uma barra só."),
    (
        "",
        "missing type for `const`",
        "Toda constante precisa ter o tipo escrito, depois de dois pontos. O Rust não o adivinha.",
    ),
    ("", "missing type for `static`", "Todo static precisa ter o tipo escrito, depois de dois pontos."),
    ("", "leading `+` is not supported", "Não se escreve um + antes de um número. Para somar e guardar, é += e não =+"),
    ("", "has no postfix increment", "O Rust não tem ++. Para somar 1, escreva += 1"),
    ("", "has no prefix increment", "O Rust não tem ++. Para somar 1, escreva += 1"),
    ("", "has no postfix decrement", "O Rust não tem --. Para tirar 1, escreva -= 1"),
    (
        "",
        "comparison operators cannot be chained",
        "Não dá para emendar comparações, como em 1 < x < 5. Faça duas e junte-as com &&",
    ),
    ("", "invalid comparison operator", "Essa comparação não existe em Rust. Diferente é != e igual é =="),
    ("", "expected expression, found `let` statement", "Um let não cabe nesse lugar."),
    (
        "",
        "expected one of `:`, `@`, or `|`",
        "O tipo de cada parâmetro de uma função é obrigatório: nome, dois pontos e tipo.",
    ),
    ("", "expected `;`", "Falta um ponto e vírgula no fim da instrução. Ele costuma faltar na linha anterior."),
    (
        "",
        "found keyword `else`",
        "O else vem logo depois da chave que fecha o if. Não pode haver nada entre os dois, nem ;",
    ),
    (
        "",
        "arguments in format string",
        "O texto tem uma quantidade de lacunas {} diferente da quantidade de valores que vêm depois
dele.",
    ),
    (
        "",
        "argument in format string",
        "O texto tem uma quantidade de lacunas {} diferente da quantidade de valores que vêm depois
dele.",
    ),
    (
        "",
        "argument never used",
        "Há um valor a mais depois do texto. Cada valor precisa de uma lacuna {} que o mostre.",
    ),
    (
        "",
        "arguments never used",
        "Há valores a mais depois do texto. Cada valor precisa de uma lacuna {} que o mostre.",
    ),
    (
        "",
        "format argument must be a string literal",
        "O primeiro item do println! precisa ser um texto entre aspas. Para mostrar uma variável,
use {} dentro dele.",
    ),
    (
        "",
        "invalid format string",
        "O texto do println! tem uma chave fora do lugar. Entre { e } só cabe o nome de uma
variável, e não uma conta ou uma chamada. Para mostrar uma chave de verdade, escreva-a
duas vezes.",
    ),
    (
        "",
        "cannot find macro",
        "O Rust não conhece uma macro com esse nome. Confira se não há uma letra trocada antes da
exclamação.",
    ),
    // Nomes que o Rust não conhece.
    ("", "cannot find function `println`", "O println! é uma macro, e não uma função. A exclamação faz parte do nome."),
    ("", "found macro `", "Isso é uma macro, e não uma função. A exclamação faz parte do nome."),
    (
        "",
        "cannot find value `self`",
        "O self só existe em um método que o recebe como primeiro parâmetro: &self ou &mut self.",
    ),
    (
        "E0423",
        "",
        "Isso é o nome de um tipo, e não de um valor. Para usar algo que pertence ao tipo, separe
com :: e não com um ponto.",
    ),
    (
        "E0425",
        "function",
        "O Rust não conhece uma função com esse nome. Ou ela não foi criada, ou está escrita de
outro jeito, ou está em um módulo e falta o caminho até ela.",
    ),
    (
        "E0425",
        "cannot find type",
        "O Rust não conhece esse tipo. Ou ele não foi criado, ou está escrito de outro jeito, ou
falta trazê-lo com use.",
    ),
    (
        "E0425",
        "",
        "O Rust não conhece esse nome. Ou ele ainda não foi criado nesse ponto, ou está escrito de
outro jeito, ou só existe dentro de outro bloco ou de outro tipo.",
    ),
    (
        "E0412",
        "",
        "O Rust não conhece esse tipo. Ou ele não foi criado, ou está escrito de outro jeito, ou
falta trazê-lo com use.",
    ),
    (
        "E0433",
        "",
        "O Rust não conhece o nome que vem antes do ::. Ou está escrito de outro jeito, ou falta
trazê-lo com use no começo do arquivo.",
    ),
    ("E0432", "", "O use pede algo que não existe nesse caminho. Confira cada parte dele."),
    ("E0405", "", "O Rust não conhece esse trait. Ou está escrito de outro jeito, ou falta trazê-lo com use."),
    ("E0404", "", "Aqui precisa vir o nome de um trait, e isso é outra coisa."),
    ("E0531", "", "O padrão usa um nome que não existe. Uma opção de enum leva o nome do tipo na frente, com ::"),
    ("E0532", "", "Isso não pode ser usado como padrão em um match."),
    ("E0261", "", "Esse tempo de vida não foi declarado. Ele aparece primeiro entre < >, depois do nome da função."),
    ("E0428", "", "Há duas coisas com o mesmo nome no mesmo lugar."),
    ("E0415", "", "Dois parâmetros da função têm o mesmo nome."),
    ("E0416", "", "O mesmo nome aparece duas vezes no padrão."),
    ("E0601", "", "Todo programa precisa de uma função chamada main."),
    ("E0603", "", "Isso existe, mas é privado do módulo. Para ser usado de fora, precisa de pub na frente."),
    ("E0616", "", "Esse campo existe, mas é privado do módulo em que o tipo foi criado."),
    ("E0624", "", "Esse método existe, mas é privado do módulo em que foi criado."),
    ("E0451", "", "Esse campo existe, mas é privado do módulo em que o tipo foi criado."),
    // Variáveis.
    ("E0384", "argument", "Um parâmetro só pode ser mudado se tiver mut na frente do nome."),
    ("E0384", "", "Essa variável não pode mudar. Se a ideia é que mude, crie-a com let mut"),
    ("E0381", "", "A variável foi criada, mas pode chegar a este ponto sem ter recebido um valor."),
    ("E0434", "", "Uma função criada com fn não enxerga as variáveis de fora dela. Uma closure enxerga: |x| x + 1"),
    ("E0435", "", "Aqui só serve um valor conhecido antes de o programa rodar, como uma const, e não uma variável."),
    ("E0070", "", "O que está à esquerda do = não é algo que possa receber um valor."),
    ("E0067", "", "O que está à esquerda não é algo que possa receber um valor."),
    // Tipos que não combinam.
    ("E0308", "`if` and `else`", "O if e o else precisam dar valores do mesmo tipo, porque só um deles vai ser usado."),
    (
        "E0317",
        "",
        "Para um if dar um valor, ele precisa de um else: sem ele, não haveria valor quando a
condição é falsa.",
    ),
    ("E0308", "`match` arms", "Todas as opções do match precisam dar valores do mesmo tipo."),
    (
        "E0308",
        "expected `bool`, found `()`",
        "Aqui precisa vir uma condição, que dá true ou false. Um = sozinho guarda um valor: para
comparar, use ==",
    ),
    ("E0308", "expected `bool`", "Aqui precisa vir uma condição, que dá true ou false."),
    (
        "E0308",
        "because this is `()`",
        "Um dos lados da comparação é (), que quer dizer nada. O valor não chegou até ali: veja de
onde ele deveria vir. Nem tudo devolve um valor: o sort, por exemplo, só muda a própria lista.",
    ),
    (
        "E0308",
        "expected `()`",
        "Há um valor em um lugar onde nada era esperado. Se ele é o resultado da função, o tipo
dele precisa aparecer depois de -> na primeira linha dela. Se é para sair antes do fim,
falta um return ou um break.",
    ),
    (
        "E0308",
        "found `()`",
        "Era esperado um valor, mas isso não dá nenhum. Em um bloco ou em uma função, o ponto e
vírgula depois da última linha joga fora o valor dela.",
    ),
    (
        "E0308",
        "expected `String`, found `&str`",
        "Um texto entre aspas é um &str, e aqui precisa vir um String. Converta com .to_string()",
    ),
    (
        "E0308",
        "expected `char`, found `&str`",
        "Aqui precisa vir uma letra só, que é um char e vai entre aspas simples. Entre aspas duplas
é um texto.",
    ),
    (
        "E0308",
        "expected `&str`, found `char`",
        "Aqui precisa vir um texto, entre aspas duplas. Entre aspas simples é um char.",
    ),
    (
        "E0308",
        "expected `&str`, found `String`",
        "Aqui precisa vir um texto emprestado. Escreva um & na frente do String.",
    ),
    (
        "E0308",
        "expected `&str`",
        "Aqui precisa vir um texto, e isso é de outro tipo. Uma variável não muda de tipo depois de criada.",
    ),
    ("E0308", "expected `Option", "Aqui precisa vir um talvez: Some(valor) quando há um valor, ou None quando não há."),
    (
        "E0308",
        "expected `Result",
        "Aqui precisa vir um Result: Ok(valor) quando deu certo, ou Err(erro) quando não deu.",
    ),
    (
        "E0308",
        "found `Option",
        "Isso é um Option, que pode estar vazio, e não o valor que há dentro dele. Abra-o antes,
com match, if let ou unwrap_or.",
    ),
    (
        "E0308",
        "found `Result",
        "Isso é um Result, que pode ser um erro, e não o valor que há dentro dele. Abra-o antes,
com match, ? ou unwrap_or.",
    ),
    (
        "E0308",
        "found `&str`",
        "Isso é um texto, e aqui precisa vir outra coisa. Para fazer de um texto um número, use parse.",
    ),
    (
        "E0308",
        "expected `&",
        "Aqui precisa vir uma referência. Ou falta um & na frente do valor, ou, em uma comparação,
falta um asterisco do outro lado.",
    ),
    (
        "E0308",
        "found `&",
        "Isso é uma referência, e aqui precisa vir o próprio valor. Um asterisco na frente chega
até ele.",
    ),
    (
        "E0308",
        "",
        "Esse valor não é do tipo que precisa vir aqui. A mensagem diz o que era esperado
(expected) e o que veio (found).",
    ),
    (
        "E0277",
        "can't compare",
        "Esses dois tipos não podem ser comparados. Confira se um deles não é uma referência, um
talvez ou nada, que é escrito ().",
    ),
    (
        "E0277",
        "cannot be indexed by",
        "Não dá para usar isso entre colchetes. Uma posição de lista precisa ser um usize, e as
letras de um texto não podem ser pedidas pela posição: percorra-as com chars.",
    ),
    (
        "E0277",
        "`?` operator can only be used",
        "O ? sai da função devolvendo o erro, então a função também precisa devolver um Result ou
um Option.",
    ),
    (
        "E0277",
        "`?` couldn't convert the error",
        "O erro que o ? encontrou não é do tipo que a função promete, e o Rust não sabe converter
um no outro. Quem ensina isso é um impl From<ErroDeLa> for MeuErro.",
    ),
    ("E0271", "", "O tipo que sai daqui não é o que era esperado. A mensagem diz qual é cada um."),
    (
        "E0277",
        "doesn't implement `Debug`",
        "O Rust não sabe mostrar esse tipo com {:?}. Peça que ele aprenda, com #[derive(Debug)] em
cima do tipo.",
    ),
    (
        "E0277",
        "doesn't implement `std::fmt::Display`",
        "O Rust não sabe mostrar esse tipo com {}. Um tipo seu precisa de um impl do trait Display.
Muitos dos que já vêm prontos, como as listas, só podem ser mostrados com {:?}",
    ),
    (
        "E0277",
        "is not an iterator",
        "Um for só percorre sequências, e isso não é uma. Para repetir um número de vezes, use um
intervalo, como 0..n",
    ),
    (
        "E0277",
        "between threads safely",
        "Isso não pode ser usado por mais de uma thread. No lugar do Rc, use o Arc; no lugar do
RefCell, use o Mutex.",
    ),
    (
        "E0277",
        "cannot be known at compilation time",
        "O Rust precisa saber o tamanho desse valor. Use uma referência, com &, ou guarde-o em um Box.",
    ),
    (
        "E0277",
        "cannot be built from",
        "O collect não sabe juntar esses itens no tipo pedido. Confira o tipo dos itens e o da coleção.",
    ),
    (
        "E0277",
        "to `",
        "Não dá para fazer essa conta com esses dois tipos. Os números precisam ser do mesmo tipo:
converta um deles com as.",
    ),
    (
        "E0277",
        "cannot multiply",
        "Não dá para fazer essa conta com esses dois tipos. Os números precisam ser do mesmo tipo:
escreva a casa decimal, como em 3.0, ou converta uma variável com as.",
    ),
    (
        "E0277",
        "cannot divide",
        "Não dá para fazer essa conta com esses dois tipos. Os números precisam ser do mesmo tipo:
escreva a casa decimal, como em 3.0, ou converta uma variável com as.",
    ),
    (
        "E0277",
        "cannot subtract",
        "Não dá para fazer essa conta com esses dois tipos. Os números precisam ser do mesmo tipo:
escreva a casa decimal, como em 3.0, ou converta uma variável com as.",
    ),
    (
        "E0277",
        "",
        "Falta uma capacidade a esse tipo: ele não tem o trait que é exigido aqui. A mensagem diz
qual é.",
    ),
    (
        "E0369",
        "to `Option",
        "Um Option pode estar vazio, então não dá para fazer contas com ele. Abra-o antes, com
match ou unwrap_or.",
    ),
    (
        "E0369",
        "cannot add `&str` to `&str`",
        "Dois textos emprestados não se somam. Monte um novo com format!(\"{a}{b}\")",
    ),
    (
        "E0369",
        "applied to type `&",
        "Um dos lados é uma referência, e não o próprio valor. Um asterisco na frente chega até ele.",
    ),
    (
        "E0369",
        "binary operation `==`",
        "O Rust não sabe comparar valores desse tipo. Peça que ele aprenda, com
#[derive(PartialEq)] em cima do tipo.",
    ),
    (
        "E0369",
        "",
        "O Rust não sabe fazer essa operação com esse tipo. Se o tipo é genérico, diga do que ele
precisa ser capaz, como em <T: PartialOrd>.",
    ),
    ("E0368", "`&mut", "Isso é uma referência, e não o número. Um asterisco na frente chega até ele."),
    ("E0368", "", "Essa operação não existe para esse tipo."),
    ("E0600", "", "Essa operação, ! ou -, não existe para esse tipo."),
    ("E0604", "", "Só um u8 pode ser convertido em char com as."),
    ("E0605", "", "O as só converte números e outros tipos simples. Um texto vira número com parse."),
    ("E0606", "", "O as não faz essa conversão. Se é uma referência, chegue antes ao valor, com um asterisco."),
    ("E0614", "", "O asterisco segue uma referência até o valor, mas isso já é o próprio valor."),
    (
        "E0608",
        "",
        "Os colchetes não funcionam com esse tipo. O valor de uma tupla é lido com um ponto, como
em tupla.0",
    ),
    (
        "E0282",
        "",
        "O Rust não conseguiu descobrir um tipo sozinho. Escreva-o, depois de dois pontos, na
criação da variável.",
    ),
    (
        "E0283",
        "",
        "Mais de um tipo serviria aqui, e o Rust não escolhe por você. Escreva-o, depois de dois
pontos, na criação da variável.",
    ),
    (
        "E0284",
        "",
        "Mais de um tipo serviria aqui, e o Rust não escolhe por você. Escreva-o, depois de dois
pontos, na criação da variável.",
    ),
    // Funções, campos e métodos.
    ("E0061", "", "A quantidade de valores passados é diferente da quantidade de parâmetros da função."),
    ("E0057", "", "A quantidade de valores passados é diferente da quantidade de parâmetros da closure."),
    ("E0618", "", "Os parênteses chamam uma função, mas isso não é uma."),
    ("E0069", "", "A função promete um valor, então o return precisa vir com um."),
    ("E0609", "(", "Essa tupla não tem essa posição. Elas começam em 0."),
    ("E0609", "", "Esse tipo não tem um campo com esse nome."),
    ("E0610", "", "Um valor simples, como um número, não tem campos."),
    ("E0615", "", "Isso é um método, e não um campo. Para chamá-lo, faltam os parênteses."),
    ("E0560", "", "Essa struct não tem um campo com esse nome."),
    (
        "E0063",
        "",
        "Ao criar um valor desse tipo, todos os campos precisam ser preenchidos. A mensagem diz
qual falta.",
    ),
    ("E0062", "", "O mesmo campo foi preenchido duas vezes."),
    ("E0124", "", "Há dois campos com o mesmo nome."),
    (
        "E0599",
        "found for array",
        "Um array tem tamanho fixo e não tem esse método. Para uma lista que cresce, use um Vec,
criado com vec![...]",
    ),
    (
        "E0599",
        "no method named `clone`",
        "Esse tipo não sabe se copiar. Peça que ele aprenda, com #[derive(Clone)] em cima do tipo.",
    ),
    (
        "E0599",
        "found for enum `Option",
        "Isso é um Option, que pode estar vazio, e não o valor que há dentro dele. Abra-o antes de
usar o método.",
    ),
    (
        "E0599",
        "found for enum `Result",
        "Isso é um Result, que pode ser um erro, e não o valor que há dentro dele. Abra-o antes de
usar o método.",
    ),
    ("E0599", "no variant", "Esse enum não tem uma opção com esse nome."),
    (
        "E0599",
        "trait bounds were not satisfied",
        "O método existe, mas só para tipos com outras capacidades. Costuma faltar algo no derive
de um dos tipos.",
    ),
    (
        "E0599",
        "",
        "Esse tipo não tem uma função ou um método com esse nome. Ou está escrito de outro jeito,
ou não foi criado, ou, se não recebe self, é chamado pelo tipo, com ::",
    ),
    ("E0689", "", "O Rust não sabe de que tipo é esse número. Escreva o tipo na criação da variável."),
    // Match e padrões.
    (
        "E0004",
        "",
        "O match precisa tratar todos os casos possíveis, e falta algum. A mensagem mostra quais. O
_ vale para qualquer outro.",
    ),
    (
        "E0005",
        "",
        "Esse padrão pode não combinar com o valor, e o let sozinho não diz o que fazer nesse caso.
Use let com else, if let ou match.",
    ),
    ("E0023", "", "Essa opção guarda uma quantidade de valores diferente da que o padrão mostra."),
    ("E0026", "", "O padrão usa um campo que não existe nesse tipo."),
    ("E0027", "", "O padrão não menciona todos os campos. Para ignorar os outros, termine com .."),
    ("E0308", "expected enum", "Esse padrão é de outro tipo."),
    (
        "",
        "unreachable pattern",
        "Essa opção nunca vai ser escolhida, porque uma anterior já combina com tudo o que ela pega.",
    ),
    // Laços.
    ("E0268", "", "O break e o continue só existem dentro de um laço."),
    ("E0267", "", "O break e o continue não saem de uma closure para o laço de fora."),
    ("E0571", "", "Só o loop pode devolver um valor com break. O for e o while não podem."),
    ("E0426", "", "Não há nenhum laço com esse nome."),
    // Posse e empréstimo.
    (
        "E0382",
        "",
        "Esse valor já passou para outro dono e não pode mais ser usado aqui. Isso acontece ao
guardá-lo em outra variável, passá-lo a uma função ou percorrê-lo com for. Em vez disso,
empreste-o com & ou faça uma cópia com clone.",
    ),
    (
        "E0502",
        "as mutable because it is also borrowed as immutable",
        "Alguém ainda está olhando esse valor, então ele não pode mudar agora. O empréstimo dura
até a última vez em que é usado: termine de usá-lo antes de mudar.",
    ),
    (
        "E0502",
        "",
        "Esse valor está emprestado para alguém que pode mudá-lo, então ninguém mais pode olhar
agora. Termine de usar o primeiro empréstimo antes.",
    ),
    (
        "E0499",
        "",
        "Só pode existir um empréstimo &mut de um valor por vez. Termine de usar o primeiro antes
de criar o segundo.",
    ),
    ("E0503", "", "Esse valor está emprestado para alguém que pode mudá-lo. Termine de usar o empréstimo antes."),
    (
        "E0505",
        "",
        "Esse valor não pode passar para outro dono enquanto está emprestado. Termine de usar o
empréstimo antes.",
    ),
    ("E0506", "", "Esse valor não pode mudar enquanto está emprestado. Termine de usar o empréstimo antes."),
    (
        "E0507",
        "",
        "Não dá para tirar daqui um valor que só está emprestado. Use uma referência a ele ou faça
uma cópia com clone.",
    ),
    (
        "E0508",
        "",
        "Não dá para tirar um item de dentro de um array. Use uma referência a ele ou faça uma
cópia com clone.",
    ),
    (
        "E0596",
        "behind a `&` reference",
        "Isso foi emprestado com &, que só deixa olhar. Para mudar o valor, o empréstimo precisa
ser &mut, no tipo do parâmetro e em quem chama.",
    ),
    ("E0596", "", "Para mudar esse valor, a variável precisa ter sido criada com let mut"),
    (
        "E0594",
        "`self",
        "Com &self, o método só pode olhar. Para mudar um campo, o primeiro parâmetro precisa ser
&mut self.",
    ),
    (
        "E0594",
        "in an index of",
        "Os colchetes só leem um HashMap. Para mudar um valor, use insert ou
entry(chave).or_insert(valor).",
    ),
    (
        "E0594",
        "behind a `&` reference",
        "Isso foi emprestado com &, que só deixa olhar. Para mudar o valor, o empréstimo precisa
ser &mut.",
    ),
    ("E0594", "", "Para mudar esse valor, a variável precisa ter sido criada com let mut"),
    (
        "E0106",
        "",
        "Falta dizer por quanto tempo essa referência vale. Se a função devolve algo que ela mesma
criou, devolva o próprio valor, sem &. Se devolve algo que recebeu, use um tempo de vida,
como 'a. Em uma struct, prefira String a &str.",
    ),
    (
        "E0515",
        "",
        "A função devolve uma referência a algo que some quando ela termina. Devolva o próprio
valor, sem &.",
    ),
    ("E0597", "", "O valor some antes da referência que aponta para ele. Crie-o em um bloco que dure mais."),
    ("E0716", "", "Esse valor não foi guardado em lugar nenhum e some no fim da linha. Guarde-o em uma variável."),
    (
        "E0621",
        "",
        "O tempo de vida do resultado não combina com o do parâmetro. Escreva o mesmo nome, como
'a, nos dois.",
    ),
    (
        "",
        "lifetime may not live long enough",
        "O resultado pode durar mais que aquilo para que aponta. Confira o tempo de vida de cada
parâmetro.",
    ),
    (
        "E0373",
        "",
        "A closure pode durar mais que as variáveis que ela pegou emprestadas. Com move antes das
barras, ela passa a ser a dona delas.",
    ),
    ("E0521", "", "Uma referência está saindo da função, mas o que ela mostra pode sumir antes."),
    (
        "E0072",
        "",
        "O tipo contém a si mesmo, então o tamanho dele não teria fim. Guarde a parte repetida em
um Box.",
    ),
    // Traits e genéricos.
    ("E0046", "", "O impl promete tudo o que o trait pede, mas falta alguma coisa. A mensagem diz o quê."),
    ("E0407", "", "Esse método não faz parte do trait. Se ele é só do tipo, escreva-o em um impl sem o trait."),
    ("E0050", "", "O método tem uma quantidade de parâmetros diferente da que o trait pede."),
    ("E0053", "", "Os tipos do método não são os que o trait pede."),
    ("E0185", "", "O trait pede uma função sem self, e essa tem."),
    ("E0186", "", "O trait pede um método com self, e esse não tem."),
    ("E0107", "", "A quantidade de tipos ou tempos de vida entre < > está errada."),
    ("E0117", "", "Só dá para fazer um impl se o trait ou o tipo for seu."),
    ("E0119", "", "Esse tipo já tem esse trait. Confira se ele não está também no derive."),
    ("E0204", "", "Só pode ser Copy um tipo em que todos os campos são simples. Um String, por exemplo, não é."),
    ("E0592", "", "Há duas funções com o mesmo nome no impl desse tipo."),
    ("E0782", "", "Isso é um trait, e não um tipo. Use &impl Trait ou Box<dyn Trait>."),
    // Avisos que aqui contam como erro.
    (
        "",
        "unused `Result`",
        "Essa função pode falhar, e o resultado dela foi ignorado. Trate o erro com match, if let ou ?",
    ),
    (
        "",
        "unused `Map`",
        "Um iterador é preguiçoso: sozinho, não faz nada. Junte o resultado com collect ou
percorra-o com for.",
    ),
    (
        "",
        "unused `Filter`",
        "Um iterador é preguiçoso: sozinho, não faz nada. Junte o resultado com collect ou
percorra-o com for.",
    ),
    (
        "",
        "that must be used",
        "O valor dessa linha foi jogado fora, e quase sempre isso é um engano. Guarde-o ou use-o.",
    ),
    (
        "",
        "cannot return without recursing",
        "A função sempre chama a si mesma, então nunca termina. Ela precisa de um caso que devolva
um valor sem se chamar.",
    ),
    ("", "unreachable statement", "Esta linha nunca vai rodar, porque algo antes dela já sai da função ou do laço."),
    ("", "unreachable expression", "Isto nunca vai rodar, porque algo antes já sai da função ou do laço."),
    ("", "comparison is useless", "Essa comparação dá sempre o mesmo resultado, porque o tipo não chega a esse valor."),
    (
        "",
        "arithmetic operation will overflow",
        "O resultado dessa conta não cabe no tipo dos números. Use um tipo maior.",
    ),
    ("", "literal out of range", "Esse número não cabe no tipo escolhido. Use um tipo maior."),
    ("", "operation will panic", "O Rust já sabe que essa operação vai derrubar o programa. A mensagem diz por quê."),
    // Quedas com o programa rodando.
    (
        "",
        "panic: called `Option::unwrap()` on a `None`",
        "O unwrap tentou abrir um Option vazio. Trate esse caso com match, if let ou unwrap_or.",
    ),
    (
        "",
        "ParseIntError",
        "O programa tentou converter para número um texto que não é um número inteiro que caiba no
tipo pedido. Um espaço sobrando já atrapalha.",
    ),
    ("", "ParseFloatError", "O programa tentou converter para número um texto que não é um número."),
    (
        "",
        "panic: called `Result::unwrap()` on an `Err`",
        "O unwrap tentou abrir um Result que era um erro. Trate esse caso com match, ? ou unwrap_or.",
    ),
    ("", "index out of bounds", "Você pediu uma posição que não existe. A última é o tamanho menos 1."),
    ("", "out of range for slice", "O pedaço pedido vai além do fim da lista."),
    ("", "range end index", "O pedaço pedido vai além do fim da lista."),
    (
        "",
        "is not a char boundary",
        "O corte caiu no meio de uma letra que ocupa mais de um byte, como as que têm acento. Use chars.",
    ),
    ("", "attempt to divide by zero", "Uma divisão de inteiros por zero derruba o programa. Confira antes de dividir."),
    ("", "with a divisor of zero", "O resto da divisão por zero não existe. Confira antes de calcular."),
    (
        "",
        "attempt to subtract with overflow",
        "O resultado não cabe no tipo. Se ele começa com u, como u32, não aceita números negativos.",
    ),
    ("", "with overflow", "O resultado dessa conta não cabe no tipo dos números. Use um tipo maior."),
    (
        "",
        "RefCell already",
        "O valor do RefCell já está emprestado por alguém. Um empréstimo guardado em uma variável
dura até o fim do bloco.",
    ),
    (
        "",
        "already borrowed",
        "O valor do RefCell já está emprestado por alguém. Um empréstimo guardado em uma variável
dura até o fim do bloco.",
    ),
    (
        "",
        "already mutably borrowed",
        "O valor do RefCell já está emprestado por alguém. Um empréstimo guardado em uma variável
dura até o fim do bloco.",
    ),
    (
        "",
        "not yet implemented",
        "O programa chegou a um todo!, que marca um pedaço ainda por fazer. Troque-o pelo seu código.",
    ),
    ("", "not implemented", "O programa chegou a um pedaço ainda por fazer. Troque-o pelo seu código."),
    (
        "",
        "stack overflow",
        "Uma função ficou chamando a si mesma até acabar a memória reservada para isso. Falta um
caso em que ela pare.",
    ),
    ("", "memory allocation of", "A memória acabou. Costuma ser uma lista ou um texto que cresce em um laço sem fim."),
    ("", "capacity overflow", "O tamanho pedido é maior do que qualquer memória."),
    ("", "panic: ", "O próprio programa parou com um panic. A mensagem acima diz o motivo."),
    // Por último, o que é vago demais para vir antes.
    (
        "",
        "expected one of",
        "O Rust não esperava encontrar isso nesse ponto. Olhe ali e um pouco antes: costuma faltar
ou sobrar um símbolo, ou a linha não é código Rust.",
    ),
    (
        "",
        "expected ",
        "O Rust esperava encontrar outra coisa nesse ponto. Olhe ali e um pouco antes: costuma
faltar ou sobrar algo.",
    ),
];

/// None se o exercício não parou por um erro do Rust, ou se é um erro que não está na lista.
pub fn explicar(resultado: &Resultado) -> Option<&'static str> {
    if resultado.situacao == Situacao::NaoTermina {
        return Some(NAO_TERMINA);
    }
    let erro = resultado.erros.first()?;
    EXPLICACOES
        .iter()
        .find(|(codigo, trecho, _)| (codigo.is_empty() || *codigo == erro.codigo) && erro.mensagem.contains(trecho))
        .map(|(_, _, texto)| *texto)
}
