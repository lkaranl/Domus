# Roadmap de Implementação - API Domus

Baseado na arquitetura proposta, este documento serve como um checklist geral para o desenvolvimento de todas as features e rotas da API.

---

## 🏗 Fase 1: Setup e Scaffolding (Concluída)
- [x] Configurar `Cargo.toml` com dependências (axum, tokio, sqlx, utoipa, etc.).
- [x] Criar estrutura de módulos (`calendar`, `devices`, `inventory`, `monitoring`).
- [x] Configurar conexão assíncrona com MariaDB (`sqlx::MySqlPool`).
- [x] Adicionar log de validação da conexão com o banco no start do servidor.
- [x] Configurar Swagger UI com `utoipa`.
- [x] Criar endpoints de "Health Check" (`/ping`) para cada módulo.
- [x] Implementar log claro no terminal com a URL do Swagger.

---

## 🎯 Fase 2: Banco de Dados e Modelos Base
*O foco aqui é desenhar o esquema e as structs (models) para cada módulo.*

- [ ] Instalar o CLI do `sqlx` (`cargo install sqlx-cli`).
- [ ] Módulo `inventory` (Lista de Compras Domiciliar):
  - [ ] Criar migração da tabela `inventory_items` (id, nome, quantidade, categoria, comprado).
  - [ ] Criar as Structs mapeadas do banco de dados em `src/modules/inventory/models.rs`.
- [ ] Módulo `calendar` (Lembretes / Eventos da Casa):
  - [ ] Criar migração da tabela `events` (id, titulo, descricao, data_inicio, data_fim, local).
  - [ ] Criar as Structs em `src/modules/calendar/models.rs`.
- [ ] Módulo `devices` (Gestão de Dispositivos / Sensores):
  - [ ] Criar migração da tabela `devices` (id, nome, tipo, endereco_ip, status_atual).
  - [ ] Criar as Structs em `src/modules/devices/models.rs`.
- [ ] Módulo `monitoring` (Status da Rede Local):
  - [ ] Criar migração da tabela `monitoring_logs` (id, metrica, valor, data_registro).
  - [ ] Criar as Structs em `src/modules/monitoring/models.rs`.
- [ ] Executar migrações do banco.

---

## ⚙️ Fase 3: Operações CRUD / Repositórios (SQL)
*Aqui implementaremos os `repository.rs` focados no acesso aos dados.*

- [ ] Módulo `inventory`:
  - [ ] Implementar `add_item`.
  - [ ] Implementar `list_items`.
  - [ ] Implementar `update_item` (ex: marcar como comprado).
  - [ ] Implementar `delete_item`.
- [ ] Módulo `calendar`:
  - [ ] CRUD básico de eventos (criar, ler, atualizar, remover).
- [ ] Módulo `devices`:
  - [ ] CRUD básico para cadastrar dispositivos da casa.
- [ ] Módulo `monitoring`:
  - [ ] Inserir e recuperar logs de monitoramento.

---

## 🌐 Fase 4: Controladores HTTP (Handlers e Rotas)
*Expor as funções dos repositórios via Endpoints do `axum`, com os devidos retornos HTTP e integração com o Swagger.*

- [ ] Módulo `inventory`:
  - [ ] Add DTOs (Data Transfer Objects) e rotas (`POST /api/inventory`, `GET /api/inventory`, etc.).
  - [ ] Conectar ao Swagger.
- [ ] Módulo `calendar`:
  - [ ] Add DTOs e rotas (`POST /api/calendar/...`, etc.).
  - [ ] Conectar ao Swagger.
- [ ] Módulo `devices`:
  - [ ] Add DTOs e rotas (`POST /api/devices/...`, etc.).
  - [ ] Conectar ao Swagger.
- [ ] Módulo `monitoring`:
  - [ ] Add DTOs e rotas.
  - [ ] Conectar ao Swagger.

---

## 🔒 Fase 5: Features Avançadas (Futuro)
- [ ] Preparar servidor para WebSockets (Real-time updates no módulo de `devices` e `monitoring`).
- [ ] Validar DTOs utilizando `validator` crate.
- [ ] Testes Unitários de lógicas core.
- [ ] Testes de Integração com o Banco de dados HTTP.
- [ ] Criação do frontend consumindo esta API.
