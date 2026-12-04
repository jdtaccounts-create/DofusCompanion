import { createApp } from 'vue'
import 'quasar/dist/quasar.css'
import '@quasar/extras/roboto-font/roboto-font.css'
import '@dofus-companion/ui/styles.css'
import './style.css'
import App from './App.vue'

const colorScheme = window.matchMedia('(prefers-color-scheme: light)')
const applyTheme = () => {
  const savedTheme = localStorage.getItem('dofuscompanion-theme')
  document.documentElement.dataset.theme = savedTheme === 'light' || savedTheme === 'dark'
    ? savedTheme
    : colorScheme.matches ? 'light' : 'dark'
}

applyTheme()
colorScheme.addEventListener('change', () => {
  if (!localStorage.getItem('dofuscompanion-theme')) applyTheme()
})

createApp(App).mount('#app')
