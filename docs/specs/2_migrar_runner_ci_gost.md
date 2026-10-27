# Especificação 2: Migrar Runner do CI para ubuntu-latest e gost-ci-cross

- **ID do Ticket:** #2
- **Status:** Concluído (DD-TDD) (closes #2)
- **Autora:** Lumen
- **Alinhamento:** GOST 1.1.0 (Rust)

## 1. Contexto & Motivação
O runner de CI do Forgejo não suporta a etiqueta `runs-on: native`, resultando em falha imediata no agendamento do workflow.
Para normalizar a esteira de integração contínua, o pipeline deve executar no container soberano `gambi.2lp.in/lumen/gost-ci-cross:latest` sob `runs-on: ubuntu-latest`.

## 2. Requisitos Técnicos
1. Atualizar `.forgejo/workflows/ci.yaml` com `runs-on: ubuntu-latest` e `container: image: gambi.2lp.in/lumen/gost-ci-cross:latest`.
2. Incluir passos de validação: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` e `cccp check --strict`.
3. Adicionar teste de validação do workflow em `tests/ci_workflow_spec.rs`.

## 3. Critérios de Aceitação
1. Workflow válido e validado pelo teste.
2. `cccp check --strict` 100% conforme.

## 4. Registro de Fases do DD-TDD
- [x] Fase 1 (Ticket): #2
- [x] Fase 2 (Branch): `fix/2-migrar-runner-ci-gost`
- [x] Fase 3 (Spec): Especificação técnica elaborada
- [x] Fase 4 (Red Test): Teste red validando configuração do workflow (`tests/ci_workflow_spec.rs`)
- [x] Fase 5 (Green Implement): Atualização do workflow em `.forgejo/workflows/ci.yaml`
- [x] Fase 6 (Refactor): Limpeza e documentação
- [x] Fase 7 (Mutation Test): Validação de erros
- [x] Fase 8 (Quality Gate): Conformidade Gosplan
- [x] Fase 9 (Finish & Close): Concluído (closes #2)
