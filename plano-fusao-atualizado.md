# PLANO DE FUSÃO ATUALIZADO - ATOMIC AGENTS + VERCEL TEMPLATE
## Análise do código REAL atual

**Data**: 27 de Novembro de 2024  
**Código analisado**: Upload mais recente de ambos projetos

---

## 🔍 ANÁLISE DO CÓDIGO ATUAL

### **Atomic Agents Dashboard** (ATUAL):

```
packages/dashboard/
├── src/
│   ├── app/
│   │   ├── page.tsx              ← Página simples (6 linhas!)
│   │   ├── layout.tsx            ← Layout básico
│   │   ├── jobs/
│   │   │   ├── page.tsx          ← Grid 2 colunas
│   │   │   └── [id]/page.tsx    ← Job detail
│   │   ├── chat/page.tsx         ← Chat interface
│   │   └── api/
│   │       ├── jobs/             ← Job CRUD + SSE
│   │       ├── events/           ← Event stream
│   │       ├── chat/             ← Chat endpoints
│   │       ├── repos/            ← Lab512 integration
│   │       └── metrics/          ← Metrics
│   │
│   └── components/
│       ├── JobsList.tsx          ← Lista simples
│       ├── JobViewer.tsx         ← Viewer básico
│       ├── CreateJobForm.tsx     ← Form simples
│       ├── EventTimeline.tsx     ← Timeline
│       ├── BudgetMeter.tsx       ← Budget display
│       ├── AgentCard.tsx         ← Agent status
│       └── Chat.tsx              ← Chat component

package.json:
  - next: 14.1.0
  - react: 18.2.0
  - @ai-coding-team/db: 1.0.0
  - SEM Tailwind!
  - SEM shadcn/ui!
  - SEM componentes ricos!
```

**Status**: Funcional mas MUITO básico (inline styles!)

---

### **Vercel Template** (MELHOR UX):

```
coding-agent-template/
├── app/
│   ├── page.tsx                  ← Landing page linda
│   ├── layout.tsx                ← Layout com sidebar
│   ├── new/page.tsx              ← Create task flow
│   ├── tasks/
│   │   └── [taskId]/page.tsx    ← Task detail RICO
│   └── api/
│       ├── tasks/                ← Task CRUD
│       ├── sandboxes/            ← Vercel Sandbox
│       └── ... (20+ endpoints)
│
├── components/
│   ├── ui/                       ← shadcn/ui (20+ components)
│   ├── task-sidebar.tsx          ← Sidebar RICO
│   ├── file-editor.tsx           ← Monaco editor
│   ├── repo-layout.tsx           ← Layout profissional
│   ├── create-pr-dialog.tsx      ← PR management
│   ├── task-duration.tsx         ← Duration picker
│   └── ... (30+ components)
│
└── lib/
    ├── db/schema.ts              ← Drizzle ORM
    ├── hooks/                    ← Custom hooks
    └── vercel-client/            ← Vercel API

package.json:
  - next: 15.0.3
  - tailwindcss: ✅
  - shadcn/ui: ✅
  - monaco-editor: ✅
  - drizzle-orm: ✅
  - zustand: ✅
  - 50+ dependencies
```

**Status**: Production-ready UI! 🔥

---

## 💡 DECISÃO: SUBSTITUIR DASHBOARD INTEIRO

### Por quê não adaptar?

**Atomic Dashboard atual**:
- ❌ Sem Tailwind
- ❌ Sem component library
- ❌ Inline styles (!)
- ❌ UI muito básica
- ❌ Faltam features essenciais

**Vercel Template**:
- ✅ Tailwind + shadcn/ui
- ✅ UI profissional
- ✅ Componentes ricos
- ✅ Features completas
- ✅ Production-ready

**Conclusão**: Mais fácil SUBSTITUIR e conectar no backend!

---

## 🎯 NOVA ESTRATÉGIA: TRANSPLANTE

### **Não "fundir", TRANSPLANTAR UI:**

```
1. MANTER Vercel Template UI completo
   └─ app/, components/, lib/

2. SUBSTITUIR apenas backend
   └─ API routes → Atomic Agents

3. ADICIONAR Atomic insights
   └─ Budget, Quality, TDLN components
```

---

## 🏗️ ARQUITETURA DO TRANSPLANTE

```
┌─────────────────────────────────────────────────────────┐
│         FRONTEND (Vercel Template - Mantém 100%)        │
│  • app/ (todos os pages)                                │
│  • components/ (todos os UI components)                 │
│  • lib/ (hooks, utils)                                  │
│  • Tailwind + shadcn/ui                                 │
└─────────────────────┬───────────────────────────────────┘
                      │ API calls (modificar routes)
┌─────────────────────┴───────────────────────────────────┐
│         API LAYER (Híbrido - ADAPTAR)                   │
│                                                          │
│  app/api/tasks/route.ts (Vercel)                        │
│    ↓ chama                                               │
│  lib/atomic-adapter.ts (NOVO)                           │
│    ↓ traduz via                                          │
│  AtomicAgentsClient (NOVO)                              │
│    ↓ HTTP requests                                       │
│  Atomic Agents API                                       │
└─────────────────────┬───────────────────────────────────┘
                      │ HTTP
┌─────────────────────┴───────────────────────────────────┐
│         BACKEND (Atomic Agents - Mantém 100%)           │
│  • Worker pool                                          │
│  • Multi-agent system                                   │
│  • TDLN pipeline                                        │
│  • PostgreSQL ledger                                    │
│  • Lab512 Server                                        │
└─────────────────────────────────────────────────────────┘
```

---

## 📋 IMPLEMENTAÇÃO (3 FASES)

### FASE 1: SETUP ESTRUTURAL (1 dia)

#### 1.1 Copiar Vercel Template UI

```bash
# 1. Backup do dashboard atual
cd packages/dashboard
mv src src.backup

# 2. Copiar Vercel template
cp -r ~/coding-agent-template/app ./src/app
cp -r ~/coding-agent-template/components ./src/components
cp -r ~/coding-agent-template/lib ./src/lib

# 3. Copiar configs
cp ~/coding-agent-template/tailwind.config.ts ./
cp ~/coding-agent-template/components.json ./
cp ~/coding-agent-template/postcss.config.mjs ./

# 4. Update package.json (adicionar deps do Vercel)
```

#### 1.2 Atualizar package.json

**Arquivo**: `packages/dashboard/package.json`

```json
{
  "name": "@ai-coding-team/dashboard",
  "version": "1.0.0",
  "private": true,
  "scripts": {
    "dev": "next dev",
    "build": "next build",
    "start": "next start",
    "lint": "next lint"
  },
  "dependencies": {
    // Backend Atomic Agents (manter)
    "@ai-coding-team/db": "1.0.0",
    
    // Frontend Vercel Template (adicionar)
    "next": "15.0.3",
    "react": "18.2.0",
    "react-dom": "18.2.0",
    
    // UI Libraries
    "@radix-ui/react-*": "^1.0.0",  // shadcn deps
    "tailwindcss": "^3.4.0",
    "class-variance-authority": "^0.7.0",
    "clsx": "^2.0.0",
    "tailwind-merge": "^2.0.0",
    
    // Features
    "@monaco-editor/react": "^4.6.0",
    "zustand": "^4.4.0",
    "drizzle-orm": "^0.29.0",
    
    // Utils
    "date-fns": "^2.30.0",
    "lucide-react": "^0.292.0",
    "zod": "^3.22.0"
  },
  "devDependencies": {
    "@types/react": "19.2.7",
    "@types/node": "^20.0.0",
    "typescript": "^5.3.0",
    "autoprefixer": "^10.4.16",
    "postcss": "^8.4.31"
  }
}
```

---

### FASE 2: ADAPTER LAYER (1 dia)

#### 2.1 Criar Atomic Client

**Arquivo**: `packages/dashboard/lib/atomic/client.ts`

```typescript
/**
 * Cliente HTTP para Atomic Agents backend
 * Conecta Vercel UI → Atomic Agents APIs
 */

export interface JobConfig {
  goal: string;
  mode: 'mechanic' | 'genius';
  repoPath: string;
  repoSource?: 'github' | 'lab512';
}

export interface JobStatus {
  id: string;
  status: 'pending' | 'running' | 'completed' | 'failed' | 'cancelled';
  progress: number;
  agent_type?: string;
  budget: {
    steps_used: number;
    steps_max: number;
    tokens_used: number;
    cost_cents: number;
  };
}

export interface JobEvent {
  id: string;
  job_id: string;
  kind: string;
  data: any;
  created_at: string;
}

export class AtomicAgentsClient {
  private baseUrl: string;

  constructor(baseUrl = process.env.ATOMIC_API_URL || 'http://localhost:8080') {
    this.baseUrl = baseUrl;
  }

  /**
   * Create a new job
   */
  async createJob(config: JobConfig): Promise<{ jobId: string }> {
    const response = await fetch(`${this.baseUrl}/api/jobs`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(config),
    });

    if (!response.ok) {
      throw new Error(`Failed to create job: ${response.statusText}`);
    }

    return response.json();
  }

  /**
   * Get job status
   */
  async getJob(jobId: string): Promise<JobStatus> {
    const response = await fetch(`${this.baseUrl}/api/jobs/${jobId}`);
    
    if (!response.ok) {
      throw new Error(`Failed to get job: ${response.statusText}`);
    }

    return response.json();
  }

  /**
   * List jobs
   */
  async listJobs(params?: {
    status?: string;
    limit?: number;
  }): Promise<JobStatus[]> {
    const query = new URLSearchParams(params as any);
    const response = await fetch(`${this.baseUrl}/api/jobs?${query}`);
    
    if (!response.ok) {
      throw new Error(`Failed to list jobs: ${response.statusText}`);
    }

    return response.json();
  }

  /**
   * Stream job events (SSE)
   */
  async *streamJobEvents(jobId: string): AsyncIterableIterator<JobEvent> {
    const response = await fetch(`${this.baseUrl}/api/jobs/${jobId}/stream`);
    
    if (!response.ok) {
      throw new Error(`Failed to stream events: ${response.statusText}`);
    }

    const reader = response.body!.getReader();
    const decoder = new TextDecoder();
    let buffer = '';

    try {
      while (true) {
        const { done, value } = await reader.read();
        if (done) break;

        buffer += decoder.decode(value, { stream: true });
        const lines = buffer.split('\n\n');
        buffer = lines.pop() || '';

        for (const line of lines) {
          if (line.startsWith('data: ')) {
            const data = line.slice(6);
            if (data === '[DONE]') return;
            
            try {
              const event = JSON.parse(data);
              yield event;
            } catch (e) {
              console.error('Failed to parse event:', data);
            }
          }
        }
      }
    } finally {
      reader.releaseLock();
    }
  }

  /**
   * Cancel job
   */
  async cancelJob(jobId: string): Promise<void> {
    const response = await fetch(`${this.baseUrl}/api/jobs/${jobId}/cancel`, {
      method: 'POST',
    });

    if (!response.ok) {
      throw new Error(`Failed to cancel job: ${response.statusText}`);
    }
  }
}

// Singleton instance
export const atomicClient = new AtomicAgentsClient();
```

#### 2.2 Criar Task ↔ Job Adapter

**Arquivo**: `packages/dashboard/lib/atomic/adapter.ts`

```typescript
/**
 * Adapter entre Vercel Task schema e Atomic Job schema
 */

import { db } from '../db/client';
import { tasks, type Task } from '../db/schema';
import { atomicClient, type JobConfig } from './client';
import { eq } from 'drizzle-orm';

export class TaskJobAdapter {
  /**
   * Create task → Create job no Atomic Agents
   */
  async createTask(input: {
    userId: string;
    prompt: string;
    repoUrl?: string;
    selectedAgent?: string;
  }): Promise<{ taskId: string; jobId: string }> {
    // 1. Infer mode from prompt
    const mode = this.inferMode(input.prompt);

    // 2. Create task in Vercel DB
    const taskId = crypto.randomUUID();
    await db.insert(tasks).values({
      id: taskId,
      userId: input.userId,
      prompt: input.prompt,
      repoUrl: input.repoUrl,
      selectedAgent: input.selectedAgent || 'claude',
      status: 'pending',
    });

    // 3. Create job in Atomic Agents
    const { jobId } = await atomicClient.createJob({
      goal: input.prompt,
      mode,
      repoPath: this.extractRepoPath(input.repoUrl),
      repoSource: 'github', // ou 'lab512'
    });

    // 4. Link task ↔ job
    await db.update(tasks)
      .set({ 
        // Store job ID in task metadata
        // (add jobId field to schema)
      })
      .where(eq(tasks.id, taskId));

    return { taskId, jobId };
  }

  /**
   * Stream Atomic job events → Vercel task logs
   */
  async *streamTaskLogs(taskId: string) {
    // Get job ID from task
    const task = await db.query.tasks.findFirst({
      where: eq(tasks.id, taskId),
    });

    if (!task) throw new Error('Task not found');
    
    const jobId = task.agentSessionId; // Store jobId here

    // Stream events from Atomic
    for await (const event of atomicClient.streamJobEvents(jobId)) {
      // Translate Atomic event → Vercel log format
      yield this.eventToLog(event);
      
      // Update task status/progress
      await this.syncTaskStatus(taskId, event);
    }
  }

  /**
   * Translate Atomic event → Vercel log entry
   */
  private eventToLog(event: any): any {
    const typeMap: Record<string, 'info' | 'command' | 'error' | 'success'> = {
      tool_call: 'command',
      tool_result: 'info',
      error: 'error',
      analysis: 'info',
      plan: 'success',
      decision: 'info',
    };

    return {
      type: typeMap[event.kind] || 'info',
      message: this.formatEventMessage(event),
      timestamp: new Date(event.created_at),
    };
  }

  /**
   * Format event for display
   */
  private formatEventMessage(event: any): string {
    switch (event.kind) {
      case 'tool_call':
        return `🔧 ${event.tool_name}: ${event.data.description || 'Running...'}`;
      
      case 'tool_result':
        if (event.data.success) {
          return `✓ ${event.tool_name} completed`;
        }
        return `✗ ${event.tool_name} failed: ${event.data.error}`;
      
      case 'analysis':
        return `📊 Analysis: ${event.data.summary}`;
      
      case 'plan':
        return `📋 Plan created with ${event.data.steps?.length || 0} steps`;
      
      case 'decision':
        return `🤔 Decision: ${event.data.reasoning}`;
      
      case 'error':
        return `❌ Error: ${event.data.message}`;
      
      default:
        return event.data.message || 'Processing...';
    }
  }

  /**
   * Sync task status based on job events
   */
  private async syncTaskStatus(taskId: string, event: any) {
    const updates: any = {};

    // Update status
    if (event.kind === 'status_change') {
      const statusMap: Record<string, Task['status']> = {
        pending: 'pending',
        running: 'processing',
        completed: 'completed',
        failed: 'error',
        cancelled: 'stopped',
      };
      updates.status = statusMap[event.data.new_status];
    }

    // Update progress
    if (event.data.budget) {
      const { steps_used, steps_max } = event.data.budget;
      updates.progress = Math.min(100, Math.floor((steps_used / steps_max) * 100));
    }

    if (Object.keys(updates).length > 0) {
      await db.update(tasks)
        .set(updates)
        .where(eq(tasks.id, taskId));
    }
  }

  /**
   * Infer mode from prompt
   */
  private inferMode(prompt: string): 'mechanic' | 'genius' {
    const lower = prompt.toLowerCase();
    
    // Mechanic keywords
    if (/\b(fix|bug|error|debug|resolve)\b/.test(lower)) {
      return 'mechanic';
    }
    
    // Genius keywords
    if (/\b(add|implement|create|build|feature|refactor)\b/.test(lower)) {
      return 'genius';
    }
    
    // Default to mechanic for safer changes
    return 'mechanic';
  }

  /**
   * Extract repo path from URL
   */
  private extractRepoPath(repoUrl?: string): string {
    if (!repoUrl) return '.';
    
    // Extract from GitHub URL: https://github.com/user/repo
    const match = repoUrl.match(/github\.com\/([^\/]+)\/([^\/]+)/);
    if (match) {
      return `${match[1]}/${match[2]}`;
    }
    
    return repoUrl;
  }
}

// Singleton
export const taskAdapter = new TaskJobAdapter();
```

#### 2.3 Modificar API Routes

**Arquivo**: `packages/dashboard/app/api/tasks/route.ts`

```typescript
import { NextResponse } from 'next/server';
import { taskAdapter } from '@/lib/atomic/adapter';
import { getCurrentUser } from '@/lib/session';

// POST /api/tasks - Create task
export async function POST(req: Request) {
  try {
    const user = await getCurrentUser(req);
    if (!user) {
      return NextResponse.json({ error: 'Unauthorized' }, { status: 401 });
    }

    const body = await req.json();
    const { prompt, repoUrl, selectedAgent } = body;

    // Create via adapter (creates both task + job)
    const result = await taskAdapter.createTask({
      userId: user.id,
      prompt,
      repoUrl,
      selectedAgent,
    });

    return NextResponse.json({
      success: true,
      ...result,
    });
  } catch (error: any) {
    console.error('Create task error:', error);
    return NextResponse.json(
      { error: error.message },
      { status: 500 }
    );
  }
}

// GET /api/tasks - List tasks
export async function GET(req: Request) {
  try {
    const user = await getCurrentUser(req);
    if (!user) {
      return NextResponse.json({ error: 'Unauthorized' }, { status: 401 });
    }

    // Query from Vercel DB (tasks table)
    const tasks = await db.query.tasks.findMany({
      where: eq(tasks.userId, user.id),
      orderBy: desc(tasks.createdAt),
    });

    return NextResponse.json({ tasks });
  } catch (error: any) {
    console.error('List tasks error:', error);
    return NextResponse.json(
      { error: error.message },
      { status: 500 }
    );
  }
}
```

**Arquivo**: `packages/dashboard/app/api/tasks/[taskId]/stream/route.ts`

```typescript
import { taskAdapter } from '@/lib/atomic/adapter';

// GET /api/tasks/:taskId/stream - SSE
export async function GET(
  req: Request,
  { params }: { params: { taskId: string } }
) {
  const { taskId } = params;

  const encoder = new TextEncoder();

  const stream = new ReadableStream({
    async start(controller) {
      try {
        // Stream logs from Atomic Agents
        for await (const log of taskAdapter.streamTaskLogs(taskId)) {
          const data = `data: ${JSON.stringify(log)}\n\n`;
          controller.enqueue(encoder.encode(data));
        }
      } catch (error) {
        console.error('Stream error:', error);
        controller.enqueue(encoder.encode(`data: ${JSON.stringify({ 
          type: 'error', 
          message: error.message 
        })}\n\n`));
      } finally {
        controller.close();
      }
    },
  });

  return new Response(stream, {
    headers: {
      'Content-Type': 'text/event-stream',
      'Cache-Control': 'no-cache',
      'Connection': 'keep-alive',
    },
  });
}
```

---

### FASE 3: ATOMIC INSIGHTS (1 dia)

#### 3.1 Criar Atomic Insights Component

**Arquivo**: `components/atomic-insights.tsx`

```typescript
'use client';

import { useEffect, useState } from 'react';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Badge } from '@/components/ui/badge';
import { Progress } from '@/components/ui/progress';

interface AtomicInsightsProps {
  taskId: string;
}

interface Insights {
  mode: 'mechanic' | 'genius';
  agents: string[];
  budget: {
    steps_used: number;
    steps_max: number;
    tokens_used: number;
    cost_cents: number;
  };
  evaluation?: {
    correctness: number;
    efficiency: number;
    honesty: number;
    safety: number;
  };
  tdln?: {
    matched_rule: string;
    confidence: number;
  };
}

export function AtomicInsights({ taskId }: AtomicInsightsProps) {
  const [insights, setInsights] = useState<Insights | null>(null);

  useEffect(() => {
    fetch(`/api/tasks/${taskId}/atomic-insights`)
      .then(r => r.json())
      .then(setInsights)
      .catch(console.error);
  }, [taskId]);

  if (!insights) return null;

  const budgetPercent = (insights.budget.steps_used / insights.budget.steps_max) * 100;

  return (
    <Card>
      <CardHeader>
        <CardTitle className="text-sm font-medium">
          Atomic Agents Insights
        </CardTitle>
      </CardHeader>
      <CardContent className="space-y-4">
        {/* Mode */}
        <div className="flex items-center justify-between">
          <span className="text-sm text-muted-foreground">Mode</span>
          <Badge variant={insights.mode === 'mechanic' ? 'default' : 'secondary'}>
            {insights.mode}
          </Badge>
        </div>

        {/* Agent Pipeline */}
        <div className="space-y-2">
          <span className="text-sm text-muted-foreground">Pipeline</span>
          <div className="flex flex-wrap gap-1">
            {insights.agents.map((agent, i) => (
              <Badge key={i} variant="outline" className="text-xs">
                {agent}
              </Badge>
            ))}
          </div>
        </div>

        {/* Budget */}
        <div className="space-y-2">
          <div className="flex items-center justify-between">
            <span className="text-sm text-muted-foreground">Budget</span>
            <span className="text-xs font-mono">
              {insights.budget.steps_used}/{insights.budget.steps_max} steps
            </span>
          </div>
          <Progress value={budgetPercent} className="h-2" />
          <div className="flex justify-between text-xs text-muted-foreground">
            <span>{insights.budget.tokens_used.toLocaleString()} tokens</span>
            <span>${(insights.budget.cost_cents / 100).toFixed(3)}</span>
          </div>
        </div>

        {/* Quality Scores */}
        {insights.evaluation && (
          <div className="space-y-2">
            <span className="text-sm text-muted-foreground">Quality</span>
            <div className="grid grid-cols-2 gap-2">
              {Object.entries(insights.evaluation).map(([key, value]) => (
                <div key={key} className="space-y-1">
                  <div className="flex justify-between text-xs">
                    <span className="capitalize">{key}</span>
                    <span className="font-mono">{(value * 100).toFixed(0)}%</span>
                  </div>
                  <Progress value={value * 100} className="h-1" />
                </div>
              ))}
            </div>
          </div>
        )}

        {/* TDLN Info */}
        {insights.tdln && (
          <div className="space-y-1">
            <span className="text-sm text-muted-foreground">TDLN</span>
            <div className="text-xs font-mono bg-muted p-2 rounded space-y-1">
              <div>Rule: {insights.tdln.matched_rule}</div>
              <div>Confidence: {(insights.tdln.confidence * 100).toFixed(0)}%</div>
            </div>
          </div>
        )}
      </CardContent>
    </Card>
  );
}
```

#### 3.2 Integrar no Layout

**Arquivo**: `app/tasks/[taskId]/page.tsx`

```typescript
import { TaskLayout } from '@/components/repo-layout';
import { AtomicInsights } from '@/components/atomic-insights';

export default function TaskPage({ params }: { params: { taskId: string } }) {
  return (
    <TaskLayout taskId={params.taskId}>
      <div className="flex gap-4">
        {/* Main content - Vercel UI */}
        <div className="flex-1 space-y-4">
          {/* Existing Vercel components */}
          <TaskLogs taskId={params.taskId} />
          <FileChanges taskId={params.taskId} />
          <PRManagement taskId={params.taskId} />
        </div>

        {/* Sidebar - Atomic Insights */}
        <aside className="w-80 space-y-4">
          <AtomicInsights taskId={params.taskId} />
        </aside>
      </div>
    </TaskLayout>
  );
}
```

---

## 📦 ESTRUTURA FINAL

```
packages/dashboard/
├── src/
│   ├── app/                    ← Vercel Template (mantido)
│   │   ├── page.tsx
│   │   ├── layout.tsx
│   │   ├── tasks/
│   │   │   ├── [taskId]/page.tsx  ← Com AtomicInsights
│   │   │   └── ...
│   │   └── api/
│   │       └── tasks/
│   │           ├── route.ts        ← Usa taskAdapter
│   │           └── [taskId]/
│   │               └── stream/route.ts  ← SSE
│   │
│   ├── components/             ← Vercel + Atomic
│   │   ├── ui/                 ← shadcn/ui (Vercel)
│   │   ├── task-sidebar.tsx   ← Vercel
│   │   ├── file-editor.tsx    ← Vercel
│   │   ├── atomic-insights.tsx ← NOVO
│   │   └── ...
│   │
│   └── lib/
│       ├── db/                 ← Drizzle (Vercel)
│       ├── hooks/              ← Vercel
│       ├── atomic/             ← NOVO
│       │   ├── client.ts      ← HTTP client
│       │   └── adapter.ts     ← Task↔Job adapter
│       └── ...
│
├── package.json                ← Merged deps
├── tailwind.config.ts          ← Vercel
└── components.json             ← shadcn/ui config
```

---

## ✅ CHECKLIST DE IMPLEMENTAÇÃO

### Fase 1 - Setup (1 dia)
```
[ ] Backup dashboard atual (src → src.backup)
[ ] Copiar Vercel template files
    [ ] app/
    [ ] components/
    [ ] lib/
[ ] Copiar configs
    [ ] tailwind.config.ts
    [ ] components.json
    [ ] postcss.config.mjs
[ ] Atualizar package.json (merge deps)
[ ] pnpm install
[ ] pnpm build (verificar que compila)
```

### Fase 2 - Adapter (1 dia)
```
[ ] Criar lib/atomic/client.ts
    [ ] createJob()
    [ ] getJob()
    [ ] listJobs()
    [ ] streamJobEvents()
    [ ] cancelJob()
[ ] Criar lib/atomic/adapter.ts
    [ ] createTask() → createJob()
    [ ] streamTaskLogs()
    [ ] eventToLog()
    [ ] syncTaskStatus()
[ ] Modificar API routes
    [ ] app/api/tasks/route.ts
    [ ] app/api/tasks/[taskId]/stream/route.ts
[ ] Test end-to-end
    [ ] Create task
    [ ] Stream logs
    [ ] View status
```

### Fase 3 - Insights (1 dia)
```
[ ] Criar components/atomic-insights.tsx
    [ ] Mode badge
    [ ] Agent pipeline
    [ ] Budget progress
    [ ] Quality scores
    [ ] TDLN info
[ ] Criar API route atomic-insights
    [ ] GET /api/tasks/:id/atomic-insights
[ ] Integrar em task page
    [ ] Sidebar com insights
[ ] Test visual
    [ ] Layout responsive
    [ ] Real-time updates
    [ ] Error states
```

---

## 🚀 COMANDOS PARA RODAR

```bash
# 1. Setup inicial
cd packages/dashboard
pnpm install

# 2. Start Atomic backend (Terminal 1)
cd ../../
pnpm db:start
pnpm db:migrate
pnpm --filter @ai-coding-team/worker dev

# 3. Start dashboard (Terminal 2)
cd packages/dashboard
pnpm dev

# 4. Acessar
open http://localhost:3000
```

---

## 💡 VANTAGENS DO TRANSPLANTE

### vs Adaptar dashboard atual:
```
❌ Atomic atual:
  - Sem Tailwind
  - Sem component library
  - Inline styles
  - UI muito básica
  
✅ Transplante:
  - Tailwind + shadcn/ui
  - Componentes prontos
  - UI profissional
  - Muito mais rápido!
```

### Resultado:
```
UI Vercel (linda) + Backend Atomic (poderoso) = Produto completo! 🚀
```

---

## 🎯 TIMELINE

```
Dia 1: Setup estrutural
  - Copiar files
  - Merge deps
  - Build funciona

Dia 2: Adapter layer
  - AtomicClient
  - TaskAdapter
  - API routes

Dia 3: Insights + polish
  - AtomicInsights component
  - Integration
  - Testing
```

**Total: 3 dias para dashboard completo!** 🎉

---

## 🎉 RESULTADO ESPERADO

### Dashboard híbrido com:

**Do Vercel Template:**
- ✅ UI moderna (Tailwind + shadcn)
- ✅ Task management UX
- ✅ File editor (Monaco)
- ✅ PR management
- ✅ Real-time logs (SSE)

**Do Atomic Agents:**
- ✅ TDLN pipeline
- ✅ Multi-agent execution
- ✅ Budget tracking
- ✅ Quality scoring
- ✅ Audit trail completo

**Features únicas:**
- 🎯 Mode selection (mechanic/genius)
- 📊 Agent pipeline visualization
- 💰 Budget & cost tracking
- 🎨 Quality scores display
- 🔍 TDLN translation info

---

**PRONTO PARA COMEÇAR?** 🚀

Quer que eu:
1. Crie o AtomicClient primeiro?
2. Crie o TaskAdapter?
3. Crie o script de setup completo?

**Só falar!** 👀
