# perceptron_ml

Implementação educacional de um **Perceptron** em Rust, com visualização interativa da fronteira de decisão. Este projeto nasceu como ferramenta de estudo (e não como framework de machine learning) para entender, na prática e desde os fundamentos, o que acontece dentro de um dos modelos mais simples de redes neurais artificiais.

---

## Contexto e motivação

Antes de usar bibliotecas prontas de machine learning, quis compreender o que realmente acontece "por baixo dos panos" em uma inteligência artificial simples: como um neurônio recebe entradas, como os pesos influenciam o cálculo, qual papel desempenha a função de ativação e como o modelo aprende ajustando seus parâmetros.

Durante o desenvolvimento, precisei revisar conceitos de matemática do ensino fundamental e médio — equações de reta, plano cartesiano, funções lineares — e relacioná-los ao comportamento de um neurônio artificial. A implementação em Rust serviu como ponte entre teoria abstrata e código concreto: cada fórmula virou uma função, cada ajuste de peso virou uma linha de código observável.

Este repositório documenta esse processo de aprendizado. **Não pretende competir com frameworks modernos de deep learning**; é um laboratório pessoal para experimentar, errar, depurar e visualizar o aprendizado passo a passo.

---

## Objetivos de aprendizado

Ao explorar este projeto, a intenção era entender:

- O que é um Perceptron e por que ele é um marco histórico na IA
- Como entradas, pesos e bias compõem a **soma ponderada** (`z`)
- Como uma **função de ativação** transforma `z` em uma saída binária
- Como o **erro** entre saída esperada e prevista guia o ajuste dos pesos
- Como a fronteira de decisão de um classificador linear se relaciona com uma reta no plano cartesiano
- As **limitações** do Perceptron de camada única (por exemplo, funções não linearmente separáveis como XOR)

---

## O que é um Perceptron?

O Perceptron, proposto por Frank Rosenblatt na década de 1950, é um dos primeiros modelos de aprendizado de máquina inspirados no funcionamento biológico de neurônios. De forma simplificada, ele:

1. Recebe um vetor de entradas numéricas
2. Multiplica cada entrada por um **peso** correspondente
3. Soma os produtos e adiciona um **bias** (viés)
4. Aplica uma **função de ativação** para produzir a saída

Nesta implementação, o Perceptron resolve problemas de **classificação binária**: a saída é `0` ou `1`.

---

## Conceitos matemáticos utilizados

### Soma ponderada

Para entradas \( x_0, x_1, \ldots, x_n \) e pesos \( w_0, w_1, \ldots, w_n \):

\[
z = \sum_{i=0}^{n} w_i \cdot x_i + b
\]

onde \( b \) é o **bias**.

**Intuição:** cada peso mede o quanto aquela entrada "puxa" o resultado para cima ou para baixo. Um peso positivo grande amplifica o efeito de uma entrada `1`; um peso negativo inverte a influência. O bias desloca toda a fronteira de decisão, como o termo independente em uma equação de reta.

No código, isso aparece em `Perceptron::compute`:

```rust
for i in 0..self.weights.len() {
    z += self.weights[i] * inputs[i];
}
z += self.bias;
```

### Função de ativação (degrau)

Neste projeto, a ativação é uma função degrau (step function):

\[
\hat{y} = \begin{cases} 1 & \text{se } z > 0 \\ 0 & \text{caso contrário} \end{cases}
\]

Implementada em `Perceptron::predict`: se `z > 0.0`, retorna `1.0`; caso contrário, `0.0`.

### Erro

\[
\text{erro} = y_{\text{esperado}} - \hat{y}
\]

Quando a previsão está correta, o erro é `0` e nenhum ajuste ocorre. Quando está errada, o erro é `+1` ou `-1`, indicando a direção da correção.

```rust
pub fn calculate_error(&self, expected: f64, predicted: f64) -> f64 {
    expected - predicted
}
```

### Regra de aprendizado do Perceptron

Para taxa de aprendizado \( \eta \) (learning rate):

\[
w_i \leftarrow w_i + \eta \cdot \text{erro} \cdot x_i
\]
\[
b \leftarrow b + \eta \cdot \text{erro}
\]

```rust
for i in 0..self.weights.len() {
    self.weights[i] += learning_rate * error * inputs[i];
}
self.bias += learning_rate * error;
```

**Intuição:** se o modelo previu `0` mas deveria ser `1` (erro = `+1`), os pesos das entradas ativas (`1.0`) aumentam, empurrando `z` para valores positivos na próxima vez. O oposto acontece quando o erro é negativo.

### Fronteira de decisão

A condição \( z = 0 \) define a reta que separa as duas classes:

\[
w_0 \cdot x + w_1 \cdot y + b = 0
\]

Isolando \( y \):

\[
y = \frac{-w_0 \cdot x - b}{w_1}
\]

Essa equação é usada tanto no gráfico (`GraficoCartesiano`) quanto em `Perceptron::calculate_y`, permitindo visualizar como os pesos aprendidos definem uma reta no plano cartesiano.

---

## Como o Perceptron funciona (fluxo completo)

```
entrada → pesos → soma ponderada (z) → função de ativação → saída (ŷ)
                                                              ↓
                                                    erro = esperado − ŷ
                                                              ↓
                                              ajuste dos pesos e bias
                                                              ↓
                                                       aprendizado
```

1. **Entrada:** um `Sample` com `inputs` (ex.: `[1.0, 0.0]`) e `expected` (ex.: `0.0`)
2. **Cálculo de z:** produto escalar entre pesos e entradas, mais bias
3. **Previsão:** `1` se `z > 0`, senão `0`
4. **Erro:** diferença entre valor esperado e previsto
5. **Atualização:** pesos e bias ajustados pela regra do Perceptron
6. **Repetição:** o processo ocorre para cada amostra do dataset, epoch após epoch

---

## Como esses conceitos foram implementados em Rust

### Módulo `perceptron`

| Método                    | Papel                                                        |
| ------------------------- | ------------------------------------------------------------ |
| `new(input_size)`         | Cria Perceptron com pesos zerados e bias `0`                 |
| `new_random(input_count)` | Inicializa pesos aleatórios entre `-10` e `10`               |
| `reset(input_count)`      | Reinicializa pesos aleatoriamente                            |
| `compute`                 | Calcula a soma ponderada `z`                                 |
| `predict`                 | Aplica a função degrau                                       |
| `calculate_error`         | Calcula `esperado − previsto`                                |
| `update_weights`          | Aplica a regra de aprendizado                                |
| `train`                   | Treina por N epochs com saída detalhada no console (`Debug`) |
| `train_epoch`             | Executa uma epoch silenciosa (usada pela interface gráfica)  |
| `calculate_y`             | Calcula `y` na fronteira de decisão para um dado `x`         |

### Módulo `dataset`

- **`Sample`:** par `(inputs, expected)`; métodos `x()` e `y()` expõem as duas primeiras entradas para visualização 2D
- **`Dataset::and()`:** porta lógica AND — linearmente separável, adequada ao Perceptron de camada única
- **`Dataset::xor()`:** porta lógica XOR — **não** linearmente separável; um Perceptron simples não consegue aprendê-la (limitação clássica demonstrada por Minsky e Papert)

### Módulo `network` (experimentação)

Existe uma estrutura `Network` com dois Perceptrons na camada oculta e um na saída — um esboço inicial para explorar problemas como XOR, que exigem mais de uma camada. **Atualmente, essa rede não possui rotina de treinamento implementada**; ela apenas executa `predict` com pesos padrão quando a tecla `T` é pressionada na interface. Trata-se de código experimental, não de uma solução funcional para XOR.

### Módulo `UI`

Interface gráfica construída com **Iced**, exibindo:

- Plano cartesiano com eixos
- Pontos do dataset (entradas como coordenadas `(x, y)`)
- Reta de fronteira de decisão do Perceptron, atualizada conforme os pesos mudam
- Equação da fronteira: `(w₀)x + (w₁)y + (b) = 0`

O treinamento ocorre automaticamente a cada **200 ms** (uma epoch por intervalo), com taxa de aprendizado fixa em `0.1`.

### Módulo `trainer`

Contém apenas um stub (`pub struct Trainer;`) — placeholder para uma possível abstração futura de treinamento, ainda não integrado ao projeto.

### `main.rs`

Inicia a aplicação gráfica. O arquivo também preserva diversos blocos de teste comentados que foram usados durante o estudo (cálculo de `z`, previsões, atualização manual de pesos, treinamento via console).

---

## Estrutura do projeto

```
perceptron_ml/
├── Cargo.toml
├── src/
│   ├── main.rs                 # Ponto de entrada; inicia a UI
│   ├── perceptron/
│   │   ├── mod.rs
│   │   ├── perceptron.rs       # Implementação do Perceptron
│   │   └── debug.rs            # Impressão detalhada do treinamento
│   ├── dataset/
│   │   ├── mod.rs
│   │   ├── sample.rs           # Amostra (entrada + rótulo)
│   │   └── dataset.rs          # Conjuntos AND e XOR
│   ├── network/
│   │   ├── mod.rs
│   │   └── network.rs          # Rede experimental (não treinada)
│   ├── trainer/
│   │   └── trainer.rs          # Stub — não utilizado
│   └── UI/
│       ├── mod.rs
│       ├── app/
│       │   ├── app.rs          # Lógica da aplicação Iced
│       │   └── enum_message.rs
│       └── graph/
│           └── cartesian.rs    # Gráfico cartesiano e fronteira
└── .gitignore
```

---

## Tecnologias utilizadas

| Tecnologia                                       | Uso no projeto                                                                                                  |
| ------------------------------------------------ | --------------------------------------------------------------------------------------------------------------- |
| **Rust** (edition 2024)                          | Linguagem principal; tipagem estática e ownership ajudam a modelar estruturas como pesos e datasets com clareza |
| **[Iced](https://github.com/iced-rs/iced) 0.13** | Framework GUI declarativo; recursos `canvas` e `tokio` para desenhar o gráfico e gerenciar eventos              |
| **[rand](https://docs.rs/rand) 0.9**             | Inicialização aleatória de pesos (`new_random`, `reset`)                                                        |

Não há dependências de machine learning (como `ndarray`, `candle` ou `tch`). Toda a lógica do Perceptron foi escrita manualmente.

---

## Como executar o projeto

**Pré-requisitos:** [Rust](https://www.rust-lang.org/tools/install) instalado (cargo incluído).

```bash
# Clone o repositório (se aplicável) e entre na pasta
cd perceptron_ml

# Compila e executa a interface gráfica
cargo run
```

A janela **"Machine Learning"** abrirá com o gráfico cartesiano. O Perceptron treina automaticamente sobre o dataset AND.

### Controles da interface

| Tecla          | Ação                                                                                              |
| -------------- | ------------------------------------------------------------------------------------------------- |
| *(automático)* | A cada 200 ms, executa uma epoch de treinamento (`train_epoch`, learning rate `0.1`)              |
| `R`            | Reinicializa o Perceptron com pesos aleatórios (`reset`)                                          |
| `T`            | Executa `predict` da rede experimental (`Network`) para todas as amostras — apenas para depuração |

### Uso via console (código comentado)

Em `main.rs`, há exemplos comentados de uso programático sem interface gráfica: criação de dataset, treinamento com `train`, inspeção de `z`, previsões e atualização manual de pesos. Descomente os blocos desejados e ajuste `main` conforme necessário para experimentar no terminal.

Exemplo conceitual (baseado no código existente):

```rust
let dataset = Dataset::and();
let mut perceptron = Perceptron::new(2);
perceptron.train(&dataset, 0.1, 10);
```

Com `train`, cada passo do aprendizado é impresso no console via o módulo `Debug`.

---

## Exemplos de datasets

### Porta AND (`Dataset::and()`)

| Entrada \( x_0 \) | Entrada \( x_1 \) | Saída esperada |
|:-----------------:|:-----------------:|:--------------:|
| 0                 | 0                 | 0              |
| 0                 | 1                 | 0              |
| 1                 | 0                 | 0              |
| 1                 | 1                 | 1              |

As quatro combinações podem ser separadas por uma única reta — por isso o Perceptron consegue aprendê-las. Na interface, os pontos são plotados no plano e a reta azul mostra a fronteira evoluindo até classificar corretamente (quando a convergência ocorre).

### Porta XOR (`Dataset::xor()`)

| Entrada \( x_0 \) | Entrada \( x_1 \) | Saída esperada |
|:-----------------:|:-----------------:|:--------------:|
| 0                 | 0                 | 0              |
| 0                 | 1                 | 1              |
| 1                 | 0                 | 1              |
| 1                 | 1                 | 0              |

XOR **não** é linearmente separável. Um Perceptron de camada única não consegue representar essa função — independentemente de quantas epochs treine. Esse é um dos insights centrais do estudo e motivo do módulo `network` experimental.

---

## O que aprendi com o projeto

Com base no processo de desenvolvimento e estudo que originou este repositório:

- **Matemática e código se reforçam mutuamente.** Revisar equações de reta e soma ponderada no papel e depois traduzi-las para funções como `compute` e `update_weights` tornou abstrato em concreto.

- **Pesos não são números arbitrários.** Cada ajuste durante o treinamento altera a inclinação e a posição da fronteira de decisão no gráfico — ver isso acontecer em tempo real na interface foi fundamental para internalizar o conceito.

- **A função de ativação define o "corte".** O Perceptron não prevê valores contínuos; ele decide de qual lado da reta \( z = 0 \) cada ponto cai.

- **O erro guia a direção, não a magnitude.** Com saídas binárias, o erro é sempre `-1`, `0` ou `+1` — o aprendizado é discreto, diferente do gradiente contínuo usado em redes modernas.

- **Limitações importam tanto quanto capacidades.** Entender por que XOR falha com um único Perceptron esclarece por que arquiteturas multicamadas e algoritmos como backpropagation foram necessários para avanços posteriores.

- **Implementar do zero exige paciência e depuração.** Os testes incrementais preservados em `main.rs` (cálculo de `z`, previsão isolada, um passo de `update_weights`) refletem uma abordagem de construir e validar cada peça antes de integrar o todo.



# 

> *"Mais do que fazer o código funcionar, o objetivo foi compreender a relação entre matemática, programação e inteligência artificial — transformando equações em comportamento observável."*
