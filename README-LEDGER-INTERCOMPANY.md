# Ledger Intercompany - Gestão de Mútuos

## 🎯 O que é isso?

Um sistema de gestão de empréstimos intercompany (mútuos) com **rastreabilidade criptográfica** inspirado em blockchain. Desenvolvido para empresas brasileiras gerenciarem empréstimos entre parceiras com integridade verificável.

### Características Principais

1. **Ledger Imutável** - Transações em cadeia hash (blockchain-inspired)
2. **Reputação Dinâmica** - Score 0-100 baseado em comportamento de pagamento
3. **Verificação Criptográfica** - SHA-256 hash chains para auditoria
4. **Smart Matchmaking** - Pareamento automático de liquidez
5. **Dual Perspective** - Visão de A Receber e A Pagar
6. **CNPJ Integration** - Identificação de empresas brasileiras

## 🏗️ Arquitetura

### Stack Tecnológica

- **Frontend**: Next.js 16 (App Router) + React 19
- **Styling**: Tailwind CSS + Shadcn/ui components
- **Database**: Neon PostgreSQL (serverless)
- **Crypto**: SHA-256 hash chains
- **Validation**: Zod schemas

### Estrutura do Banco de Dados

```sql
-- Core Tables
companies           -- Empresas com scores de reputação
loans              -- Empréstimos com status e valores
transactions       -- Ledger imutável com hash chains
liquidity_signals  -- Sinais de disponibilidade de capital
system_config      -- Configurações globais
```

### Hash Chain System

Cada transação contém:
- `chain_hash`: SHA-256(previous_hash + transaction_data)
- `previous_chain_hash`: Link para transação anterior
- `chain_index`: Posição na cadeia

Isso permite verificação de integridade e detecção de adulteração.

## 🚀 Como Usar

### 1. Instalação

```bash
# Extrair o arquivo
tar -xzf fintech-app-fixed.tar.gz
cd fintech-app-fixed

# Instalar dependências
npm install
```

### 2. Configuração do Banco de Dados

#### Opção A: Usar Neon Database (Recomendado)

1. Crie uma conta em [neon.tech](https://neon.tech)
2. Crie um novo projeto PostgreSQL
3. Copie a connection string

```bash
# Criar .env.local
echo "DATABASE_URL=postgresql://user:pass@host/db?sslmode=require" > .env.local
```

4. Execute os scripts SQL:

```bash
# Na interface do Neon, execute:
# 1. scripts/001-complete-schema.sql  (cria tabelas)
# 2. scripts/002-seed-data.sql        (dados de exemplo)
```

#### Opção B: Modo Demo (Sem Banco)

O app funciona em modo demonstração sem banco de dados, mostrando dados mockados.

### 3. Executar

```bash
# Desenvolvimento
npm run dev

# Build para produção
npm run build
npm start
```

Acesse: `http://localhost:3000`

## 📊 Funcionalidades

### Dashboard Principal (`/`)
- Resumo financeiro (A Receber vs A Pagar)
- Saldo global líquido
- Feed de atividades recentes
- Cards de empréstimos próximos ao vencimento

### Empréstimos (`/loans`)
- Lista completa de todos os mútuos
- Filtros por status e empresa
- Criar novos empréstimos
- Visualizar detalhes individuais

### Detalhes do Empréstimo (`/loans/[id]`)
- Timeline de transações
- Verificação de integridade da cadeia
- Adicionar pagamentos/ajustes
- Download de comprovantes

### Empresas (`/companies`)
- Listagem de todas as empresas
- Health scores e reputação
- Estatísticas de empréstimos
- Sinais de liquidez

### Auditoria (`/audit`)
- Verificação criptográfica global
- Status de integridade por empréstimo
- Detecção de adulteração
- Métricas do sistema

### Configurações (`/settings`)
- Parâmetros do sistema
- Limites de crédito dinâmicos
- Freeze de novos empréstimos
- Taxas de juros padrão

## 🔐 Sistema de Integridade

### Como Funciona

1. **Transação Origem** (primeira do empréstimo):
   ```
   hash = SHA256(loan_id + amount + type + date)
   previous_hash = null
   chain_index = 0
   ```

2. **Transações Subsequentes**:
   ```
   hash = SHA256(previous_hash + current_data)
   previous_hash = hash_anterior
   chain_index = index_anterior + 1
   ```

3. **Verificação**:
   - Recalcula cada hash baseado nos dados
   - Compara com o hash armazenado
   - Verifica se previous_hash aponta corretamente
   - Se qualquer dado for alterado, a cadeia quebra

### Badge de Integridade

- 🟢 **Verde**: Cadeia íntegra, dados não alterados
- 🔴 **Vermelho**: Adulteração detectada

## 🎨 Componentes Importantes

### `lib/db.ts`
- Conexão com Neon Database
- Helper functions (getSystemConfig, calculateCreditLimit)
- Type definitions

### `lib/crypto.ts`
- `generateChainHash()`: Cria hashes SHA-256
- `verifyChain()`: Valida integridade da cadeia
- Hash formatting utilities

### `lib/format.ts`
- `formatCurrency()`: Formatação BRL
- `formatCNPJ()`: Máscara para CNPJ
- `getDueStatus()`: Calcula status de vencimento

### `components/ui/integrity-badge.tsx`
- Componente visual de verificação
- Mostra hash em tooltip
- Cores baseadas em status

## 🔧 Configurações do Sistema

As configurações estão na tabela `system_config`:

| Key | Valor Padrão | Descrição |
|-----|-------------|-----------|
| `MAX_DEBT_RATIO` | 0.4 | Máximo 40% de endividamento |
| `DYNAMIC_LIMIT_MULTIPLIER` | 1.5 | Limite = total_lent × 1.5 |
| `MIN_HEALTH_SCORE` | 50 | Score mínimo para emprestar |
| `LATE_PENALTY_PER_DAY` | 5 | Pontos perdidos por dia de atraso |
| `EARLY_PAYMENT_BONUS` | 10 | Bônus por pagamento antecipado |
| `FREEZE_NEW_LOANS` | false | Bloquear novos empréstimos |

## 📈 Cálculo de Reputação

```typescript
// Fatores que afetam o score:
- Pagamentos pontuais: +10 pontos
- Pagamentos atrasados: -5 pontos/dia
- Giver Ratio: total_lent / total_borrowed
- Alta taxa de pagamento: +bonus
- Sinalização de liquidez: +2 pontos
```

## 🔄 Fluxo Típico de Uso

1. **Criar Empresas** → Cadastrar parceiras com CNPJ
2. **Sinalizar Liquidez** → Empresa indica que tem capital disponível
3. **Criar Empréstimo** → Sistema verifica limites e score
4. **Adicionar Transações** → Pagamentos geram novos hashes
5. **Verificar Integridade** → Auditoria detecta qualquer alteração

## 🐛 Solução de Problemas

### Build Falha
```bash
# Limpar cache e reinstalar
rm -rf .next node_modules
npm install
npm run build
```

### Database não conecta
```bash
# Verificar .env.local
cat .env.local

# Testar conexão manualmente no Neon dashboard
```

### Páginas vazias
O app funciona em modo demo sem database. Se quiser dados reais, configure o Neon e execute os scripts SQL.

## 📝 Scripts SQL

### `001-complete-schema.sql`
Cria todas as tabelas, tipos, índices e triggers.

### `002-seed-data.sql`
Insere dados de exemplo:
- 3 empresas brasileiras
- 2 empréstimos de exemplo
- Transações com hash chains válidas

## 🎯 Casos de Uso

1. **Holding com Subsidiárias**: Gestão de mútuos internos
2. **Grupo Empresarial**: Empréstimos entre empresas irmãs
3. **Rede de Franquias**: Capital compartilhado
4. **Ecossistema de Startups**: Pool de liquidez

## 🚧 Limitações Atuais

- Não suporta moedas múltiplas (só BRL)
- Sem sistema de aprovações multi-nível
- Hash chain não é verdadeiramente imutável (banco pode ser alterado manualmente)
- Sem integração com assinaturas digitais (ICP-Brasil)

## 🔮 Possíveis Melhorias

1. **Blockchain Real**: Migrar para Ethereum/Polygon
2. **Smart Contracts**: Automação de pagamentos
3. **ICP-Brasil**: Integração com certificados digitais
4. **Multi-Currency**: Suporte a USD, EUR
5. **API Pública**: Endpoints REST para integrações
6. **Mobile App**: React Native companion app

## 📄 Licença

Código fornecido como exemplo educacional. Adapte conforme suas necessidades.

## 🤝 Contribuindo

Este é um projeto de demonstração. Para uso em produção:
1. Adicione autenticação robusta
2. Implemente auditoria em nível de sistema operacional
3. Configure backups regulares
4. Adicione monitoramento e alertas
5. Faça testes de penetração

## 📞 Suporte

Este código foi gerado como demonstração técnica. Para questões específicas:
- Revise a documentação do Next.js
- Consulte a documentação do Neon Database
- Verifique os exemplos no código

---

**Desenvolvido com Next.js 16, React 19, e inspirado em princípios de blockchain para integridade de dados.**
