export const WORKFLOW_CATEGORIES = [
  { key: 'TRIGGER', tone: 'fox', labelKey: 'workflow.cat.trigger' },
  { key: 'CONTROL', tone: 'violet', labelKey: 'workflow.cat.control' },
  { key: 'ACTION', tone: 'success', labelKey: 'workflow.cat.action' },
  { key: 'DELAY', tone: 'info', labelKey: 'workflow.cat.delay' },
]

export const WORKFLOW_BLOCK_CATALOG = [
  {
    type: 'trigger.order_completed',
    category: 'TRIGGER',
    labelKey: 'workflow.blocks.orderCompleted',
    ports: [{ id: 'next', labelKey: 'workflow.ports.next', tone: 'neutral' }],
    defaultConfig: {},
  },
  {
    type: 'trigger.order_refunded',
    category: 'TRIGGER',
    labelKey: 'workflow.blocks.orderRefunded',
    ports: [{ id: 'next', labelKey: 'workflow.ports.next', tone: 'neutral' }],
    defaultConfig: {},
  },
  {
    type: 'trigger.member_registered',
    category: 'TRIGGER',
    labelKey: 'workflow.blocks.memberRegistered',
    ports: [{ id: 'next', labelKey: 'workflow.ports.next', tone: 'neutral' }],
    defaultConfig: {},
  },
  {
    type: 'trigger.redemption_created',
    category: 'TRIGGER',
    labelKey: 'workflow.blocks.redemptionCreated',
    ports: [{ id: 'next', labelKey: 'workflow.ports.next', tone: 'neutral' }],
    defaultConfig: {},
  },
  {
    type: 'trigger.voucher_used',
    category: 'TRIGGER',
    labelKey: 'workflow.blocks.voucherUsed',
    ports: [{ id: 'next', labelKey: 'workflow.ports.next', tone: 'neutral' }],
    defaultConfig: {},
  },
  {
    type: 'trigger.member_birthday',
    category: 'TRIGGER',
    labelKey: 'workflow.blocks.memberBirthday',
    ports: [{ id: 'next', labelKey: 'workflow.ports.next', tone: 'neutral' }],
    defaultConfig: { days_before: 3 },
  },
  {
    type: 'trigger.points_expiring',
    category: 'TRIGGER',
    labelKey: 'workflow.blocks.pointsExpiring',
    ports: [{ id: 'next', labelKey: 'workflow.ports.next', tone: 'neutral' }],
    defaultConfig: { hours_before: 48 },
  },
  {
    type: 'trigger.member_inactive',
    category: 'TRIGGER',
    labelKey: 'workflow.blocks.memberInactive',
    ports: [{ id: 'next', labelKey: 'workflow.ports.next', tone: 'neutral' }],
    defaultConfig: { inactive_days: 30 },
  },
  {
    type: 'control.if_else',
    category: 'CONTROL',
    labelKey: 'workflow.blocks.ifElse',
    ports: [
      { id: 'true', labelKey: 'workflow.ports.true', tone: 'success' },
      { id: 'false', labelKey: 'workflow.ports.false', tone: 'danger' },
    ],
    defaultConfig: {
      condition_group: {
        op: 'AND',
        rules: [{ field: 'order.amount_vnd', operator: 'GTE', value: 100000 }],
      },
    },
  },
  {
    type: 'control.switch_tier',
    category: 'CONTROL',
    labelKey: 'workflow.blocks.switchTier',
    ports: [
      { id: 'STANDARD', labelKey: 'constants.tiers.STANDARD', tone: 'neutral' },
      { id: 'GOLD', labelKey: 'constants.tiers.GOLD', tone: 'warning' },
      { id: 'DIAMOND', labelKey: 'constants.tiers.DIAMOND', tone: 'violet' },
    ],
    defaultConfig: {},
  },
  {
    type: 'control.stop',
    category: 'CONTROL',
    labelKey: 'workflow.blocks.stop',
    ports: [],
    defaultConfig: { reason: 'COMPLETED' },
  },
  {
    type: 'action.credit_points',
    category: 'ACTION',
    labelKey: 'workflow.blocks.creditPoints',
    ports: [{ id: 'next', labelKey: 'workflow.ports.next', tone: 'neutral' }],
    defaultConfig: {
      mode: 'FORMULA',
      points: 50,
      vnd_per_point: 10000,
      multiplier: 1.0,
      max_points_cap: 500,
      expiry_days: 365,
    },
  },
  {
    type: 'action.debit_points',
    category: 'ACTION',
    labelKey: 'workflow.blocks.debitPoints',
    ports: [{ id: 'next', labelKey: 'workflow.ports.next', tone: 'neutral' }],
    defaultConfig: { mode: 'PROPORTIONAL', points: 0 },
  },
  {
    type: 'action.issue_voucher',
    category: 'ACTION',
    labelKey: 'workflow.blocks.issueVoucher',
    ports: [{ id: 'next', labelKey: 'workflow.ports.next', tone: 'neutral' }],
    defaultConfig: { reward_code: '', ttl_days: 7 },
  },
  {
    type: 'action.upgrade_tier',
    category: 'ACTION',
    labelKey: 'workflow.blocks.upgradeTier',
    ports: [{ id: 'next', labelKey: 'workflow.ports.next', tone: 'neutral' }],
    defaultConfig: { target_tier: 'GOLD' },
  },
  {
    type: 'action.send_notification',
    category: 'ACTION',
    labelKey: 'workflow.blocks.sendNotification',
    ports: [{ id: 'next', labelKey: 'workflow.ports.next', tone: 'neutral' }],
    defaultConfig: {
      channels: ['ZALO_ZNS', 'MINIAPP_INAPP'],
      message_template: 'Hello {{member.full_name}}! You earned +{{steps.last_points}} points.',
    },
  },
  {
    type: 'action.write_history',
    category: 'ACTION',
    labelKey: 'workflow.blocks.writeHistory',
    ports: [{ id: 'next', labelKey: 'workflow.ports.next', tone: 'neutral' }],
    defaultConfig: { tag: 'WORKFLOW_TAGGED' },
  },
  {
    type: 'action.outbound_webhook',
    category: 'ACTION',
    labelKey: 'workflow.blocks.outboundWebhook',
    ports: [{ id: 'next', labelKey: 'workflow.ports.next', tone: 'neutral' }],
    defaultConfig: { url: 'https://hooks.primeralabs.vn/events' },
  },
  {
    type: 'delay.duration',
    category: 'DELAY',
    labelKey: 'workflow.blocks.delayDuration',
    ports: [{ id: 'next', labelKey: 'workflow.ports.next', tone: 'neutral' }],
    defaultConfig: { duration_seconds: 3600 },
  },
  {
    type: 'delay.quiet_hours_guard',
    category: 'DELAY',
    labelKey: 'workflow.blocks.quietHours',
    ports: [{ id: 'next', labelKey: 'workflow.ports.next', tone: 'neutral' }],
    defaultConfig: { allowed_from: 8, allowed_to: 21 },
  },
  {
    type: 'delay.wait_until',
    category: 'DELAY',
    labelKey: 'workflow.blocks.waitUntil',
    ports: [{ id: 'next', labelKey: 'workflow.ports.next', tone: 'neutral' }],
    defaultConfig: { duration_seconds: 86400 },
  },
]

export const CONDITION_FIELDS = [
  { value: 'order.amount_vnd', labelKey: 'workflow.fields.orderAmount' },
  { value: 'member.total_spent_vnd', labelKey: 'workflow.fields.totalSpent' },
  { value: 'member.orders_count', labelKey: 'workflow.fields.ordersCount' },
  { value: 'member.available_points', labelKey: 'workflow.fields.availablePoints' },
  { value: 'member.tier', labelKey: 'workflow.fields.memberTier' },
  { value: 'member.inactive_days', labelKey: 'workflow.fields.inactiveDays' },
  { value: 'member.has_referrer', labelKey: 'workflow.fields.hasReferrer' },
  { value: 'order.store_code', labelKey: 'workflow.fields.storeCode' },
  { value: 'order.items', labelKey: 'workflow.fields.orderItems' },
]

export const CONDITION_OPERATORS = [
  { value: 'GTE', labelKey: 'workflow.ops.gte' },
  { value: 'LTE', labelKey: 'workflow.ops.lte' },
  { value: 'EQ', labelKey: 'workflow.ops.eq' },
  { value: 'NEQ', labelKey: 'workflow.ops.neq' },
  { value: 'IN', labelKey: 'workflow.ops.in' },
  { value: 'CONTAINS_CATEGORY', labelKey: 'workflow.ops.containsCategory' },
  { value: 'CONTAINS_ANY_SKU', labelKey: 'workflow.ops.containsSku' },
]

export function getBlockSpec(type) {
  return (
    WORKFLOW_BLOCK_CATALOG.find((b) => b.type === type) || {
      type,
      category: 'ACTION',
      labelKey: 'workflow.blocks.generic',
      ports: [{ id: 'next', labelKey: 'workflow.ports.next', tone: 'neutral' }],
      defaultConfig: {},
    }
  )
}

export function wouldCreateCycle(edges, sourceId, targetId) {
  if (!sourceId || !targetId || sourceId === targetId) return true
  const adj = new Map()
  for (const e of edges || []) {
    if (!adj.has(e.source)) adj.set(e.source, [])
    adj.get(e.source).push(e.target)
  }
  const visited = new Set([targetId])
  const stack = [targetId]
  while (stack.length > 0) {
    const curr = stack.pop()
    if (curr === sourceId) return true
    for (const nxt of adj.get(curr) || []) {
      if (!visited.has(nxt)) {
        visited.add(nxt)
        stack.push(nxt)
      }
    }
  }
  return false
}

export function autoLayoutWorkflowGraph(nodes, edges) {
  const list = Array.isArray(nodes) ? nodes : []
  if (list.length === 0) return []
  const adj = new Map()
  for (const e of edges || []) {
    if (!adj.has(e.source)) adj.set(e.source, [])
    adj.get(e.source).push(e.target)
  }
  const root = list.find((n) => String(n.type || '').startsWith('trigger.')) || list[0]
  const depth = new Map([[root.id, 0]])
  const q = [root.id]
  while (q.length > 0) {
    const u = q.shift()
    const d = depth.get(u) || 0
    for (const v of adj.get(u) || []) {
      if (!depth.has(v)) {
        depth.set(v, d + 1)
        q.push(v)
      }
    }
  }
  const layers = new Map()
  for (const n of list) {
    const d = depth.has(n.id) ? depth.get(n.id) : 0
    if (!layers.has(d)) layers.set(d, [])
    layers.get(d).push(n)
  }
  return list.map((n) => {
    const d = depth.has(n.id) ? depth.get(n.id) : 0
    const row = layers.get(d) || [n]
    const idx = row.findIndex((item) => item.id === n.id)
    const startX = 280 - ((row.length - 1) * 230) / 2
    return {
      ...n,
      position: {
        x: Math.max(24, Math.round(startX + idx * 230)),
        y: 36 + d * 136,
      },
    }
  })
}
