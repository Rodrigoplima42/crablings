<p align="center">
  <img src="logo.svg" alt="crablings" width="520">
</p>

102 exercícios curtos, em português, para aprender o básico de Rust. Cada um é
um programa quebrado ou incompleto: você conserta, salva e vê o resultado na
hora. É irmão do javalings, do cpplings, do sharplings, do gopherlings e do
snakelings.

> [!IMPORTANT]
> - **Tudo aqui foi gerado por IA:** o código, os exercícios, as soluções, as
>   dicas, a teoria, a logo e este texto, com o Claude Code, da Anthropic. Pode
>   haver erros.
> - **Só funciona em Linux.**
> - **Inspirado no [rustlings](https://github.com/rust-lang/rustlings)**, o
>   projeto que deu origem à ideia. Este não é uma tradução dele: os exercícios
>   são outros. Também não é oficial nem tem ligação com ele.

Precisa do Rust 1.85 ou mais novo. Se ainda não tem, o caminho oficial é o
[rustup](https://rustup.rs). Não há mais nada para instalar.

## Como usar

```sh
git clone https://github.com/Rodrigoplima42/crablings.git
cd crablings
./crablings
```

Deixe o programa aberto em um terminal e edite, no seu editor, o arquivo que
ele indicar dentro de `exercicios/`. A cada vez que você salva, ele compila e
roda de novo.

A pasta `exercicios/` é criada na primeira vez que você roda. Ela e o seu
progresso ficam só no seu computador: o git ignora os dois.

| Tecla | O que faz |
|-------|-----------|
| `d` | **Dica.** Explica em português o erro atual e mostra uma dica. Aperte de novo para a próxima, cada vez mais direta |
| `e` | **Teoria.** Explica o que está por trás do exercício, com outro exemplo e os enganos mais comuns. Aperte de novo para voltar |
| `n` | Vai para o próximo, depois que o exercício passa |
| `p` | Pula o exercício e deixa para depois |
| `l` | Mostra o progresso e permite ir para qualquer exercício |
| `r` | Recomeça o exercício do zero (pede confirmação) |
| `t` | Reseta tudo: devolve todos os exercícios ao original e zera o progresso (pede para digitar `sim`) |
| `s` | Sai. O progresso fica salvo |

Também há comandos avulsos, como `./crablings rodar 12`, `./crablings dica 12` e
`./crablings teoria 12`. Veja todos com `./crablings ajuda`.

Abra no editor a pasta `crablings`, e não um arquivo solto: é assim que o
rust-analyzer entende os exercícios. Para rodar um deles sem o crablings:

```sh
cargo run --bin ex009_tipos
```

## O que ele reprova além do normal

O Rust só avisa sobre alguns enganos e segue em frente. Aqui, estes contam como
erro: ignorar um `Result` ou um iterador, código que nunca roda, opção de
`match` que nunca é escolhida, comparação que dá sempre o mesmo resultado e
função que chama a si mesma sem parar. Os outros avisos não aparecem.

## Temas

| Exercícios | Tema |
|-----------|------|
| 1 a 5 | Primeiros passos |
| 6 a 13 | Variáveis e tipos |
| 14 a 20 | Operadores |
| 21 a 25 | `if` e `match` |
| 26 a 31 | Laços |
| 32 a 38 | Funções |
| 39 a 40 | Memória: pilha e heap |
| 41 a 49 | Posse e empréstimo |
| 50 a 56 | Textos e leitura do teclado |
| 57 a 64 | Listas, mapas e conjuntos |
| 65 a 71 | Structs e métodos |
| 72 a 79 | Enums e `Option` |
| 80 a 84 | Erros e `Result` |
| 85 a 89 | Traits e tipos genéricos |
| 90 a 94 | Closures e iteradores |
| 95 a 96 | Módulos |
| 97 a 98 | `Rc` e `RefCell` |
| 99 a 101 | Threads, canais e `Mutex` |
| 102 | Desafio final |

## Como mexer no conteúdo

- `conteudo/originais`: os exercícios como o aluno os recebe. São copiados para
  `exercicios/`, e só o que ainda não existe lá é copiado.
- `conteudo/solucoes`: uma solução para cada exercício.
- `conteudo/dicas`: as dicas, da mais leve à mais direta, separadas por `~`.
- `conteudo/teoria`: a teoria de cada exercício. A primeira linha é o título, e as
  linhas recuadas com 4 espaços são código.
- `teste/teste.rs`: a verificação que os exercícios usam.
- `src/explicador.rs`: a explicação de cada erro.
- `src/realce.rs`: as cores dos exemplos de código da teoria.
- `Cargo.toml`: a lista dos exercícios, só para o editor e o `cargo`. Um
  exercício novo precisa entrar nela.
- `logo.svg` e `icone.svg`: a logo, com e sem o nome.

A ordem é a do nome dos arquivos. No cabeçalho de um exercício, o bloco
`// Saída esperada:` é comparado com o que o programa imprime, e o bloco
`// Entrada do programa:` é o que ele recebe como se fosse digitado.

Depois de mudar algo, rode `./crablings validar`, ou
`./crablings validar 12 13` para conferir só alguns: ele confere se todo
original falha, se toda solução passa, se todo erro tem explicação e se nenhuma
teoria está faltando.

## Licença

[MIT](LICENSE). Você pode usar, modificar e distribuir à vontade, mantendo o aviso
da licença. O projeto é entregue como está, sem nenhuma garantia, e o autor não
se responsabiliza por problemas causados pelo uso.
