use std::collections::HashMap;
use std::io::{self, Read};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
struct Product {
    id: u32,
    name: String,
    category: String,
    brand: String,
}

// O índice de busca, que é a nossa tabela hash.
// A chave é a palavra-chave e o valor é um vetor de IDs de produtos.
type SearchIndex = HashMap<String, Vec<u32>>;

fn main() {
    println!("Iniciando o sistema de busca da MegaStore...");

    // Simula o carregamento do catálogo de produtos
    let products = load_products_data();

    // 1. Indexação dos produtos na tabela hash
    let mut index = SearchIndex::new();
    println!("Indexando {} produtos...", products.len());
    for product in &products {
        index_product(&mut index, product);
    }
    println!("Indexação concluída!");

    // 2. Simula o loop de busca do usuário
    loop {
        println!("\nDigite o termo de busca (ou 'sair' para fechar):");
        let mut query = String::new();
        io::stdin().read_line(&mut query).expect("Falha ao ler a entrada");
        let query = query.trim();

        if query == "sair" {
            break;
        }

        // 3. Realiza a busca e exibe os resultados
        let results = search(&index, query);
        if results.is_empty() {
            println!("Nenhum resultado encontrado para '{}'.", query);
        } else {
            println!("\nResultados para '{}':", query);
            for product_id in results {
                // Encontra e exibe o produto original (simulação)
                if let Some(product) = products.iter().find(|p| p.id == *product_id) {
                    println!("- ID: {}, Nome: {}, Categoria: {}, Marca: {}", 
                             product.id, product.name, product.category, product.brand);
                }
            }
        }
    }

    println!("\nSistema de busca encerrado.");
}

// Função para simular o carregamento de dados (poderia ser de um arquivo ou banco de dados)
fn load_products_data() -> Vec<Product> {
    vec![
        Product { id: 1, name: "Smartphone X", category: "eletronicos".to_string(), brand: "marca-a".to_string() },
        Product { id: 2, name: "Notebook Gamer Pro", category: "eletronicos".to_string(), brand: "marca-b".to_string() },
        Product { id: 3, name: "Livro de Rust", category: "livros".to_string(), brand: "editora-x".to_string() },
        Product { id: 4, name: "Smartphone Y", category: "eletronicos".to_string(), brand: "marca-c".to_string() },
        Product { id: 5, name: "Cadeira de Escritório", category: "moveis".to_string(), brand: "cadeiras-plus".to_string() },
    ]
}

// Função que indexa as palavras-chave de um produto na tabela hash
fn index_product(index: &mut SearchIndex, product: &Product) {
    // Indexa o nome do produto
    for word in product.name.to_lowercase().split_whitespace() {
        index.entry(word.to_string()).or_insert_with(Vec::new).push(product.id);
    }
    // Indexa a categoria e a marca
    index.entry(product.category.to_lowercase()).or_insert_with(Vec::new).push(product.id);
    index.entry(product.brand.to_lowercase()).or_insert_with(Vec::new).push(product.id);
}

// Função que realiza a busca na tabela hash
fn search(index: &SearchIndex, query: &str) -> Vec<&u32> {
    let query = query.to_lowercase();
    if let Some(product_ids) = index.get(&query) {
        // Usa `dedup` para remover IDs duplicados, caso um produto apareça em mais de uma busca
        let mut results = product_ids.iter().collect::<Vec<_>>();
        results.dedup(); 
        results
    } else {
        Vec::new()
    }
}