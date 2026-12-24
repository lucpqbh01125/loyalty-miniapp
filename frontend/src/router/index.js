import { createRouter, createWebHashHistory, createWebHistory } from 'vue-router'
import { ROLES } from '@/constants'
import { isNativeZaloMiniAppMode } from '@/services/zalo.bridge'
import { workspaceStore } from '@/stores/workspace.store'
import CustomerAppShell from '@/views/customer-app/CustomerAppShell.vue'
import MiniPosShell from '@/views/mini-pos/MiniPosShell.vue'
import MerchantPortalShell from '@/views/merchant-portal/MerchantPortalShell.vue'
import PlatformAdminShell from '@/views/platform-admin/PlatformAdminShell.vue'
import ZaloCallbackView from '@/views/auth/ZaloCallbackView.vue'

const routes = [
  { path: '/', redirect: '/app' },
  {
    path: '/app',
    name: 'CustomerMiniApp',
    component: CustomerAppShell,
    meta: { role: ROLES.CUSTOMER },
  },
  {
    path: '/pos',
    name: 'MerchantMiniPos',
    component: MiniPosShell,
    meta: { role: ROLES.STAFF_POS },
  },
  {
    path: '/portal',
    name: 'MerchantPortal',
    component: MerchantPortalShell,
    meta: { role: ROLES.MERCHANT_ADMIN },
  },
  {
    path: '/platform',
    name: 'PlatformAdmin',
    component: PlatformAdminShell,
    meta: { role: ROLES.PLATFORM_ADMIN },
  },
  {
    path: '/auth/zalo/callback',
    name: 'ZaloCallback',
    component: ZaloCallbackView,
  },
  { path: '/:pathMatch(.*)*', redirect: '/app' },
]

const router = createRouter({
  history: isNativeZaloMiniAppMode() ? createWebHashHistory() : createWebHistory(),
  routes,
})

router.afterEach((to) => {
  if (to.meta?.role) {
    workspaceStore.activeRole = to.meta.role
  }
})

export default router
