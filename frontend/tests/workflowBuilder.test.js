import fs from 'node:fs'
import path from 'node:path'
import { describe, expect, it } from 'vitest'
import { workflowApi, platformApi } from '@/api'
import {
  WORKFLOW_BLOCK_CATALOG,
  autoLayoutWorkflowGraph,
  wouldCreateCycle,
} from '@/utils/workflowCatalog'

const srcRoot = path.resolve(process.cwd(), 'src')

function readSrc(relPath) {
  return fs.readFileSync(path.join(srcRoot, relPath), 'utf8')
}

describe('Primera Visual Workflow Builder', () => {
  it('provides DAG cycle detection, auto-layout, and full block catalog', () => {
    expect(WORKFLOW_BLOCK_CATALOG.length).toBeGreaterThanOrEqual(20)

    const edges = [
      { id: 'e1', source: 'a', target: 'b' },
      { id: 'e2', source: 'b', target: 'c' },
    ]
    expect(wouldCreateCycle(edges, 'c', 'a')).toBe(true)
    expect(wouldCreateCycle(edges, 'a', 'a')).toBe(true)
    expect(wouldCreateCycle(edges, 'c', 'd')).toBe(false)

    const laidOut = autoLayoutWorkflowGraph(
      [
        { id: 'a', type: 'trigger.order_completed', position: { x: 0, y: 0 } },
        { id: 'b', type: 'control.if_else', position: { x: 0, y: 0 } },
      ],
      [{ id: 'e1', source: 'a', target: 'b' }]
    )
    expect(laidOut[1].position.y).toBeGreaterThan(laidOut[0].position.y)
  })

  it('exposes complete workflowApi and platformApi workflow health contracts', () => {
    for (const fn of [
      'getTemplates',
      'listWorkflows',
      'getWorkflow',
      'createWorkflow',
      'saveDraft',
      'validateWorkflow',
      'simulateWorkflow',
      'publishWorkflow',
      'toggleStatus',
      'rollbackVersion',
      'triggerCohort',
      'listExecutions',
      'getExecution',
      'retryExecution',
    ]) {
      expect(typeof workflowApi[fn]).toBe('function')
    }
    expect(typeof platformApi.getWorkflowsHealth).toBe('function')
    expect(typeof platformApi.killSwitchWorkflow).toBe('function')
  })

  it('mounts PortalWorkflowsView in MerchantPortalShell with Foxgo UI primitives', () => {
    const shell = readSrc('views/merchant-portal/MerchantPortalShell.vue')
    expect(shell).toContain('PortalWorkflowsView')
    expect(shell).toContain("key: 'workflows'")

    const view = readSrc('views/merchant-portal/PortalWorkflowsView.vue')
    expect(view).toContain('PageHeader')
    expect(view).toContain('CCard')
    expect(view).toContain('VButton')
    expect(view).toContain('WorkflowCanvasStudio')
  })
})
