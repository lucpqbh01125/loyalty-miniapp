import VButton from './VButton.vue'
import VInput from './VInput.vue'
import VSelect from './VSelect.vue'
import VStatus from './VStatus.vue'
import CCard from './CCard.vue'
import VTextarea from './VTextarea.vue'
import VLanguage from './VLanguage.vue'

export { VButton, VInput, VSelect, VStatus, CCard, VTextarea, VLanguage }

export const FoxgoUiPlugin = {
  install(app) {
    app.component('VButton', VButton)
    app.component('VInput', VInput)
    app.component('VSelect', VSelect)
    app.component('VStatus', VStatus)
    app.component('CCard', CCard)
    app.component('VTextarea', VTextarea)
    app.component('VLanguage', VLanguage)
  },
}
