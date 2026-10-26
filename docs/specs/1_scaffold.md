# Especificação 1: Scaffold e Inicialização do joaju-templates

- **ID do Ticket:** #1
- **Status:** Concluído (Fase 9)
- **Autora:** Lumen
- **Alinhamento:** GOST 1.1.0 (Rust)

## 1. Contexto & Escopo
Crate autônoma e soberana `joaju-templates` para empacotamento, distribuição e resolução em tempo de compilação/execução de templates Typst acadêmicos (UFSC, ABNT), estilos CSL e referências bibliográficas.

## 2. Implementação
- Crate type `["rlib", "staticlib"]`
- CLI com subcomandos `list` e `show`
- Assets embutidos: `trabalho-ufsc.typ`, `template.typ`, `referencias.bib`, estilos CSL (ABNT, UFSC, Vancouver)
- Publicação no registro soberano `gambi` (`v0.1.0`)
