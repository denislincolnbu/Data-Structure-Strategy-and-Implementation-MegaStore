# Sistema de Busca Otimizado para Catálogo de Produtos - MegaStore

## Descrição do Projeto

Este projeto é uma prova de conceito para um sistema de busca otimizado, desenvolvido para resolver os problemas de lentidão e imprecisão no catálogo de produtos da "MegaStore". A solução utiliza a linguagem de programação Rust, conhecida por seu desempenho e segurança, e implementa um índice de busca baseado em **Tabelas Hash** para garantir buscas rápidas e eficientes.

O objetivo principal é demonstrar como uma estrutura de dados bem escolhida pode otimizar drasticamente a performance de uma aplicação, mesmo com um grande volume de dados.

## Tecnologias Utilizadas

* **Rust**: Linguagem de programação para a implementação do sistema.
* **Cargo**: O gerenciador de pacotes e sistema de build do Rust.
* **serde / serde_json**: Crates (bibliotecas) Rust para serialização e desserialização de dados, facilitando a manipulação do catálogo de produtos.

## Arquitetura do Sistema

A arquitetura do sistema é simples e focada na performance:

1.  **Indexação:** Ao iniciar, o sistema carrega o catálogo de produtos e constrói um índice de busca na memória. Este índice é uma `HashMap` (tabela hash) onde cada chave é uma palavra-chave (do nome, categoria ou marca do produto) e o valor é uma lista de IDs de produtos relacionados.
2.  **Busca:** Quando uma consulta é feita, o sistema busca o termo na tabela hash. O acesso direto à chave garante uma busca em tempo constante (O(1)), o que é extremamente rápido, independentemente do tamanho do catálogo.
3.  **Resultados:** A partir da lista de IDs encontrados, o sistema retorna os detalhes dos produtos correspondentes.

## Algoritmos e Estruturas de Dados Utilizados

A estrutura de dados principal utilizada é a **Tabela Hash**, implementada em Rust como `std::collections::HashMap`. A escolha desta estrutura é a principal razão para o bom desempenho do sistema de busca, pois ela permite acesso e recuperação de dados de forma quase instantânea.

## Considerações sobre Desempenho e Escalabilidade

* **Desempenho:** A busca em uma tabela hash é, em média, uma operação de tempo constante (O(1)). Isso significa que o tempo de busca não aumenta com o número de produtos, tornando o sistema ideal para catálogos com milhões de itens.
* **Escalabilidade:** A solução é escalável, pois pode ser executada em máquinas com mais memória RAM para acomodar um catálogo de produtos maior. O uso de Rust garante que o consumo de recursos seja otimizado.

## Como Executar o Sistema de Busca

1.  Certifique-se de que o Rust e o Cargo estão instalados.
2.  Clone este repositório.
3.  Navegue até a pasta do projeto no terminal.
4.  Execute o comando abaixo para compilar e rodar o sistema:
    ```bash
    cargo run
    ```
5.  Siga as instruções na tela para digitar os termos de busca.

## Como Executar os Testes

Para rodar os testes unitários e de integração, navegue até a pasta do projeto no terminal e execute:
```bash
cargo test
