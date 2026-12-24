export function buildVendorSamplePayload(
  vendor = 'SAPO',
  {
    eventType = 'ORDER_PAID',
    orderId = 'HD-2026-8801',
    amountVnd = 350000,
    phone = '0912345678',
    customerName = 'Nguyen Minh Anh',
  } = {}
) {
  const v = String(vendor || 'SAPO').toUpperCase()
  const isRefund = eventType === 'ORDER_REFUNDED'
  const amount = Number(amountVnd) || 350000

  if (v === 'KIOTVIET') {
    return {
      Id: 'kv-hook-2026',
      Attempt: 1,
      Notifications: [
        {
          Action: isRefund ? 'invoice.refund' : 'invoice.update',
          Data: [
            {
              Code: orderId,
              Total: amount,
              TotalPayment: amount,
              ContactNumber: phone,
              CustomerName: customerName,
              StatusValue: isRefund ? 'Refunded' : 'Completed',
            },
          ],
        },
      ],
    }
  }

  if (v === 'SAPO' || v === 'HARAVAN') {
    return {
      order_number: orderId,
      total_price: `${amount}.00`,
      currency: 'VND',
      financial_status: isRefund ? 'refunded' : 'paid',
      customer: {
        phone,
        first_name: customerName,
        last_name: '',
      },
    }
  }

  if (v === 'IPOS' || v === 'POSAPP' || v === 'CUKCUK' || v === 'POS365') {
    return {
      tran_id: orderId,
      final_amount: amount,
      status: isRefund ? 'REFUNDED' : 'PAID',
      customer_phone: phone,
      customer_name: customerName,
    }
  }

  return {
    event_type: isRefund ? 'ORDER_REFUNDED' : 'ORDER_PAID',
    external_order_id: orderId,
    amount_vnd: amount,
    phone,
    full_name: customerName,
  }
}

export function buildNormalizedPreview(
  vendor = 'SAPO',
  {
    eventType = 'ORDER_PAID',
    orderId = 'HD-2026-8801',
    amountVnd = 350000,
    phone = '0912345678',
    customerName = 'Nguyen Minh Anh',
  } = {}
) {
  const v = String(vendor || 'SAPO').toUpperCase()
  return {
    vendor: v,
    action: eventType,
    external_order_id: orderId,
    amount_vnd: Number(amountVnd) || 350000,
    phone,
    customer_name: customerName,
    auto_enroll_if_new_phone: true,
    idempotency_key: `wh:${v.toLowerCase()}:${eventType.toLowerCase()}:${orderId}`,
  }
}

export function getVendorFieldMappings(vendor = 'SAPO') {
  const v = String(vendor || 'SAPO').toUpperCase()
  if (v === 'KIOTVIET') {
    return [
      {
        source: 'Notifications[0].Action',
        target: 'action',
        noteKey: 'platform.guide.mapActionKiotviet',
      },
      {
        source: 'Notifications[0].Data[0].Code',
        target: 'external_order_id',
        noteKey: 'platform.guide.mapOrderId',
      },
      {
        source: 'Notifications[0].Data[0].TotalPayment',
        target: 'amount_vnd',
        noteKey: 'platform.guide.mapAmount',
      },
      {
        source: 'Notifications[0].Data[0].ContactNumber',
        target: 'phone',
        noteKey: 'platform.guide.mapPhoneAutoEnroll',
      },
      {
        source: 'Notifications[0].Data[0].CustomerName',
        target: 'customer_name',
        noteKey: 'platform.guide.mapCustomerName',
      },
    ]
  }
  if (v === 'SAPO' || v === 'HARAVAN') {
    return [
      {
        source: 'financial_status',
        target: 'action',
        noteKey: 'platform.guide.mapActionSapo',
      },
      {
        source: 'order_number / name',
        target: 'external_order_id',
        noteKey: 'platform.guide.mapOrderId',
      },
      {
        source: 'total_price',
        target: 'amount_vnd',
        noteKey: 'platform.guide.mapAmount',
      },
      {
        source: 'customer.phone / billing_address.phone',
        target: 'phone',
        noteKey: 'platform.guide.mapPhoneAutoEnroll',
      },
      {
        source: 'customer.first_name + last_name',
        target: 'customer_name',
        noteKey: 'platform.guide.mapCustomerName',
      },
    ]
  }
  if (v === 'IPOS' || v === 'POSAPP' || v === 'CUKCUK' || v === 'POS365') {
    return [
      { source: 'status', target: 'action', noteKey: 'platform.guide.mapActionGeneric' },
      {
        source: 'tran_id / bill_code',
        target: 'external_order_id',
        noteKey: 'platform.guide.mapOrderId',
      },
      {
        source: 'final_amount / total_amount',
        target: 'amount_vnd',
        noteKey: 'platform.guide.mapAmount',
      },
      {
        source: 'customer_phone',
        target: 'phone',
        noteKey: 'platform.guide.mapPhoneAutoEnroll',
      },
      {
        source: 'customer_name',
        target: 'customer_name',
        noteKey: 'platform.guide.mapCustomerName',
      },
    ]
  }
  return [
    { source: 'event_type', target: 'action', noteKey: 'platform.guide.mapActionGeneric' },
    { source: 'external_order_id', target: 'external_order_id', noteKey: 'platform.guide.mapOrderId' },
    { source: 'amount_vnd', target: 'amount_vnd', noteKey: 'platform.guide.mapAmount' },
    { source: 'phone / member_code', target: 'phone', noteKey: 'platform.guide.mapPhoneAutoEnroll' },
    { source: 'full_name', target: 'customer_name', noteKey: 'platform.guide.mapCustomerName' },
  ]
}

export function getVendorAdminSetupKey(vendor = 'SAPO') {
  const v = String(vendor || 'SAPO').toUpperCase()
  if (v === 'KIOTVIET') return 'platform.guide.vendorStepsKiotviet'
  if (v === 'SAPO') return 'platform.guide.vendorStepsSapo'
  if (v === 'HARAVAN') return 'platform.guide.vendorStepsHaravan'
  if (v === 'CUSTOM_API') return 'platform.guide.vendorStepsCustom'
  return 'platform.guide.vendorStepsFnB'
}

export function getOpenApiEndpointsCatalog({
  origin = 'http://localhost:5173',
  apiKey = 'YOUR_TENANT_API_KEY',
  vendor = 'SAPO',
  connectorCode = 'PRIMERA-SAPO-01',
} = {}) {
  const safeOrigin = String(origin || 'http://localhost:5173').replace(/\/$/, '')
  const safeVendor = String(vendor || 'SAPO').toUpperCase()
  const safeCode = String(connectorCode || 'PRIMERA-SAPO-01').toUpperCase()
  const safeKey = apiKey || 'YOUR_TENANT_API_KEY'
  const sampleWebhook = buildVendorSamplePayload(safeVendor, {
    eventType: 'ORDER_PAID',
    orderId: `${safeVendor}-8801`,
    amountVnd: 350000,
    phone: '0912345678',
    customerName: 'Nguyen Minh Anh',
  })

  return [
    {
      key: 'webhook',
      method: 'POST',
      path: `/api/open/v1/webhooks/${safeVendor}/${safeCode}`,
      titleKey: 'platform.guide.epWebhookTitle',
      descKey: 'platform.guide.epWebhookDesc',
      headers: ['X-Api-Key (or ?api_key=...)', 'Content-Type: application/json'],
      sampleBody: sampleWebhook,
      curl: `curl -X POST "${safeOrigin}/api/open/v1/webhooks/${safeVendor}/${safeCode}?api_key=${safeKey}" -H "Content-Type: application/json" -d '${JSON.stringify(sampleWebhook)}'`,
    },
    {
      key: 'members',
      method: 'POST',
      path: '/api/open/v1/members',
      titleKey: 'platform.guide.epMembersTitle',
      descKey: 'platform.guide.epMembersDesc',
      headers: ['X-Api-Key', 'Content-Type: application/json'],
      sampleBody: { full_name: 'Nguyen Minh Anh', phone: '0912345678' },
      curl: `curl -X POST "${safeOrigin}/api/open/v1/members" -H "X-Api-Key: ${safeKey}" -H "Content-Type: application/json" -d '{"full_name":"Nguyen Minh Anh","phone":"0912345678"}'`,
    },
    {
      key: 'balance',
      method: 'GET',
      path: '/api/open/v1/balance?phone=0912345678',
      titleKey: 'platform.guide.epBalanceTitle',
      descKey: 'platform.guide.epBalanceDesc',
      headers: ['X-Api-Key'],
      sampleBody: null,
      curl: `curl -X GET "${safeOrigin}/api/open/v1/balance?phone=0912345678" -H "X-Api-Key: ${safeKey}"`,
    },
    {
      key: 'transactions',
      method: 'POST',
      path: '/api/open/v1/transactions',
      titleKey: 'platform.guide.epTransactionsTitle',
      descKey: 'platform.guide.epTransactionsDesc',
      headers: ['X-Api-Key', 'Idempotency-Key', 'Content-Type: application/json'],
      sampleBody: {
        phone: '0912345678',
        customer_name: 'Nguyen Minh Anh',
        auto_enroll: true,
        external_order_id: 'ERP-2026-0091',
        amount_vnd: 350000,
        pos_vendor: safeVendor,
        connector_code: safeCode,
      },
      curl: `curl -X POST "${safeOrigin}/api/open/v1/transactions" -H "X-Api-Key: ${safeKey}" -H "Idempotency-Key: erp-2026-0091" -H "Content-Type: application/json" -d '{"phone":"0912345678","auto_enroll":true,"external_order_id":"ERP-2026-0091","amount_vnd":350000,"pos_vendor":"${safeVendor}","connector_code":"${safeCode}"}'`,
    },
    {
      key: 'refund',
      method: 'POST',
      path: '/api/open/v1/refund',
      titleKey: 'platform.guide.epRefundTitle',
      descKey: 'platform.guide.epRefundDesc',
      headers: ['X-Api-Key', 'Idempotency-Key', 'Content-Type: application/json'],
      sampleBody: {
        phone: '0912345678',
        external_order_id: 'ERP-2026-0091',
        points_to_deduct: 35,
        reason: 'Customer returned order on POS',
      },
      curl: `curl -X POST "${safeOrigin}/api/open/v1/refund" -H "X-Api-Key: ${safeKey}" -H "Idempotency-Key: refund-2026-0091" -H "Content-Type: application/json" -d '{"phone":"0912345678","external_order_id":"ERP-2026-0091","points_to_deduct":35}'`,
    },
    {
      key: 'rewards',
      method: 'GET',
      path: '/api/open/v1/rewards',
      titleKey: 'platform.guide.epRewardsTitle',
      descKey: 'platform.guide.epRewardsDesc',
      headers: ['X-Api-Key'],
      sampleBody: null,
      curl: `curl -X GET "${safeOrigin}/api/open/v1/rewards" -H "X-Api-Key: ${safeKey}"`,
    },
    {
      key: 'redemptions',
      method: 'POST',
      path: '/api/open/v1/redemptions',
      titleKey: 'platform.guide.epRedemptionsTitle',
      descKey: 'platform.guide.epRedemptionsDesc',
      headers: ['X-Api-Key', 'Content-Type: application/json'],
      sampleBody: { phone: '0912345678', reward_id: 'REWARD_UUID' },
      curl: `curl -X POST "${safeOrigin}/api/open/v1/redemptions" -H "X-Api-Key: ${safeKey}" -H "Content-Type: application/json" -d '{"phone":"0912345678","reward_id":"REWARD_UUID"}'`,
    },
    {
      key: 'confirm',
      method: 'POST',
      path: '/api/open/v1/confirm',
      titleKey: 'platform.guide.epConfirmTitle',
      descKey: 'platform.guide.epConfirmDesc',
      headers: ['X-Api-Key', 'Content-Type: application/json'],
      sampleBody: { one_time_code: 'RDM-8K4P2X' },
      curl: `curl -X POST "${safeOrigin}/api/open/v1/confirm" -H "X-Api-Key: ${safeKey}" -H "Content-Type: application/json" -d '{"one_time_code":"RDM-8K4P2X"}'`,
    },
  ]
}
