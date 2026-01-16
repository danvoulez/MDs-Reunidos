# LogLine Discovery Lab: Architecture Overview

## Executive Summary

LogLine Discovery Lab is a cutting-edge computational discovery platform that integrates molecular dynamics simulation, digital twin technology, and advanced AI-driven analysis for scientific breakthroughs, with an initial focus on HIV research. The system combines LogLine Warp's runtime infrastructure with LogLine Fold's protein folding engine to create an auditable, reproducible research pipeline.

## 🎯 Mission

Build a **computable scientific discovery laboratory** capable of:
- Executing molecular simulations and structural analyses (folding, energy, RMSD)
- Integrating physical and digital worlds via **Bidirectional Digital Twin** technology
- Detecting deep patterns using **structural similarity**, **topology**, and **ST-GNN** (Spatio-Temporal Graph Neural Networks)
- Generating **computable spans**, **contracts (.lll)**, **agents**, and **manuscripts**
- Operating 100% **local-first** on Mac mini + iPhones + IDE with Copilot

## 🏗️ System Architecture

### Core Components

#### 1. **Computational Core** (`warp_core/`)
- Modular execution engine for agents and workflows
- Computable contracts (`.lll` files) for discovery
- Append-only ledger (`*.ndjson`) for audit trails
- Event bus for real-time computation

#### 2. **Molecular Simulation - FOLD** (`loglinefold/`)
- `folding_runtime.rs`: Physical simulation executor
- `rollback.rs`: Auditable trajectory reversal
- `manuscript_generator.rs`: Automated scientific paper generation
- Supports proteins like chignolin, gp41 (HIV envelope)

#### 3. **Digital Twin Bridge** (`digital_twin_bridge/`)
- `BidirectionalTwinBridge`: Core synchronization engine
- `DistributedSystemTwinEngine`: For computational systems (e.g., HIV models)
- `MolecularDynamicsTwinEngine`: For protein simulations
- Real-time WebSocket monitoring and event streaming

#### 4. **Advanced Analytics** (`structural_similarity/`)
- **Graphlet Kernel**: Local graph similarity using `petgraph` + `rayon`
- **Mapper Algorithm**: Topological Data Analysis (TDA) with DBSCAN
- **ST-GNN**: Spatio-Temporal Graph Neural Network via PyTorch
- Outputs: embeddings, attention weights, structural similarity scores

#### 5. **Causal Analysis** (`causal_engine/`)
- Cross-domain causal inference graphs
- Temporal rule-based discovery
- Generates hypothesis chains from span data
- Configurable confidence thresholds

#### 6. **Discovery Orchestration** (`discovery_agent/`)
- LLM-powered institutional agent
- Generates experiments, hypotheses, causal analyses
- Produces computable manuscripts (`.md`, `.lll`)
- Example output:
  ```json
  {
    "hypothesis": "Latent reservoirs in adipose tissue correlate with RMSD in gp41",
    "method": "ST-GNN + Mapper",
    "result": "Transition region detected between 150ps-300ps with high instability"
  }
  ```

### Data Architecture

#### Universal Span Schema
All data flows through a standardized span format:
```json
{
  "span_id": "span::folding::gp41::001",
  "protein": "gp41",
  "energy_series": [1.2, 0.9, 0.4, 1.1],
  "rmsd_series": [2.0, 3.0, 6.5, 4.5],
  "instability_flag": true,
  "timestamp": "2025-09-29T20:00:00Z",
  "flow": "protein_folding",
  "workflow": "hiv_reservoir_mapping"
}
```

#### Storage Layers
1. **NDJSON Ledger**: Append-only audit log (`ledger/spans/*.ndjson`)
2. **PostgreSQL**: Normalized relational mirror for fast queries
3. **Contracts**: Computable `.lll` files for reproducibility

### Workflow Pipeline

1. **Subject Initiation** → Select protein/mutation/sample
2. **Protocol Design** → Configure simulation parameters
3. **Input Acquisition** → Fetch structures with integrity checks
4. **Simulation Execution** → Run folding/twin cycles
5. **Analytics Processing** → Apply similarity/causal engines
6. **Review & Sign-off** → Scientific validation checkpoints
7. **Manuscript Generation** → Automated paper assembly
8. **Archive & Publish** → Immutable release bundles

## 🧬 HIV Research Focus

### Target Proteins
- **gp41**: HIV envelope protein (fusion mechanism)
- **gp120**: Surface glycoprotein
- **Rev**: Regulatory protein
- **Proteases**: Enzyme targets

### Success Metrics
- Reservoir reduction: >2 logs
- RMSD > 5.0 = protein instability
- EMD < 0.2 = structural stability
- Remission duration: >4 years

## 🚀 Execution

### Quick Start
```bash
cd logline_discovery
cargo run -p hiv_discovery_runner

# Run complete discovery pipeline
./scripts/run_lab.sh

# Generate manuscript
cargo run -p manuscript_generator -- spans/folding/gp41_folding.json
```

### Key Commands
- `diagnose`: Verify environment setup
- `quickstart`: Run demo with sample data
- `ingest`: Import simulation data
- `watch`: Monitor for new spans
- `causal`: Analyze causal relationships
- `serve`: Launch HTTP API
- `fold`: Execute folding contracts

### Service API
```bash
cargo run -p hiv_discovery_runner -- serve --address 127.0.0.1:4040
```

Endpoints:
- `GET /health`: Service health check
- `GET /executions`: List all execution runs
- `GET /executions/{id}/spans`: Get spans for execution
- `GET /executions/{id}/causal`: Run causal analysis

## 🎨 User Experience

### Design Principles
1. **Joyful Flow**: Kinetic dashboards with scrubable timelines
2. **Scientific Gravitas**: Full audit trails and LaTeX export
3. **Narrative Cohesion**: HIV storyline threaded throughout

### UI Features
- Glassmorphism design from LogLine Fold
- 3D molecular viewers and twin consoles
- Real-time span streaming
- Publication mode for peer review
- Statistical validation badges

## 🔐 Scientific Integrity

### Auditability
- Every action logged as timestamped span
- Cryptographic hashing of all artifacts
- Git-tracked contracts and parameters
- PostgreSQL append-only tables

### Reproducibility
- One-click experiment replication
- Parameter provenance tracking
- Uncertainty interval reporting
- FAIR data principles compliance

## 🛣️ Development Roadmap

### Phase 1: Data Plumbing (Week 1)
- Fold output adapters
- Warp ledger integration
- CLI ingestion commands

### Phase 2: Analytics Core (Weeks 2-3)
- Folding analysis refinement
- Complete causal ruleset
- ST-GNN integration

### Phase 3: Orchestration (Weeks 4-5)
- Service API expansion
- Rollback/checkpoint flows
- Manuscript templates

### Phase 4: Experience Layer (Weeks 6-7)
- Dashboard UI port
- Live visualization
- WebSocket feeds

### Phase 5: Validation (Weeks 8-9)
- HIV scenario testing
- Property-based tests
- Documentation polish

## 🤝 Integration Points

- **LogLine Warp**: Provides span ledger and rollback infrastructure
- **LogLine Fold**: Supplies protein simulation engine and UI components
- **External Tools**: PyTorch for neural networks, PostgreSQL for storage
- **Standards**: NDJSON for logs, Markdown for docs, LaTeX for papers

## 📚 Next Steps

1. Set up PostgreSQL and run migrations
2. Ingest real protein folding data
3. Configure digital twin scenarios
4. Launch dashboard prototype
5. Run first HIV discovery pipeline

---

*LogLine Discovery Lab: Where computational biology meets reproducible science.*
