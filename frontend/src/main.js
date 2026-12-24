import { createApp } from 'vue'
import App from './App.vue'
import router from './router'
import { I18nPlugin } from './i18n'
import { FoxgoUiPlugin } from './components/ui'
import './styles/main.css'

function resolveMountContainer() {
  let el = document.getElementById('app')
  if (!el) {
    el = document.createElement('div')
    el.id = 'app'
    document.body.appendChild(el)
  }
  return el
}

createApp(App).use(router).use(I18nPlugin).use(FoxgoUiPlugin).mount(resolveMountContainer())
