// A função `search` é a unidade central do seu projeto, por isso, a testamos aqui.
#[test]
fn test_search() {
    // 1. Prepara um índice de busca de teste
    let mut index = std::collections::HashMap::new();
    index.insert("celular".to_string(), vec![1, 5]);
    index.insert("notebook".to_string(), vec![2]);
    index.insert("livro".to_string(), vec![3]);
    index.insert("videogame".to_string(), vec![4]);

    // 2. Realiza a busca e verifica os resultados
    let results = super::search(&index, "celular");
    assert_eq!(results, vec![&1, &5]);

    // Teste para um termo que não existe
    let no_results = super::search(&index, "tv");
    assert!(no_results.is_empty());
}