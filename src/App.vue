<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { check, type DownloadEvent, type Update } from '@tauri-apps/plugin-updater'
import { DcAction, DcFrostPanel } from '@dofus-companion/ui'

type SharedDataStatus = {
  dataDirectory: string
  dataDirectoryExists: boolean
  catalogAvailable: boolean
  itemCount: number
  recipeCount: number
  itemSetCount: number
  syncEngineAvailable: boolean
}

type SyncEvent = {
  kind?: string
  endpoint?: string
  done?: number
  total?: number
  message?: string
  changed?: boolean
}

type ApplicationStatus = {
  id: string
  name: string
  description: string
  iconUrl: string
  previewUrl: string
  releaseStatus: string
  installed: boolean
  installedVersion: string | null
  latestVersion: string | null
  downloadedVersion: string | null
  canInstall: boolean
  canLaunch: boolean
  updateAvailable: boolean
}

type ApplicationRunningState = { id: string; running: boolean }
type ApplicationInstallEvent = {
  applicationId: string
  message: string
  done?: number | null
  total?: number | null
}
type UpdatePreferences = { autoDownload: boolean; autoInstall: boolean; forceCloseBeforeInstall: boolean }
type UpdatePreferenceKey = 'autoDownload' | 'autoInstall' | 'forceCloseBeforeInstall'

const UPDATE_PREFERENCES_KEY = 'dofuscompanion-update-preferences'
const THEME_KEY = 'dofuscompanion-theme'
const preferenceRows = [
  { id: 'DofusCompanion', name: 'DofusCompanion', description: 'Le launcher se redémarre après son installation.' },
  { id: 'BuildPlanner', name: 'BuildPlanner', description: 'Création et comparaison de builds.' },
  { id: 'CraftPlanner', name: 'CraftPlanner', description: 'Planification de crafts et de ressources.' },
  { id: 'Almanax', name: 'Almanax', description: 'Préparation des offrandes sur une période.' },
  { id: 'QuestPlanner', name: 'QuestPlanner', description: 'Suivi des quêtes et de leurs objectifs.' },
]
const makeDefaultPreferences = (): Record<string, UpdatePreferences> =>
  Object.fromEntries(preferenceRows.map(({ id }) => [id, {
    autoDownload: false,
    autoInstall: false,
    forceCloseBeforeInstall: false,
  }]))
const browserPreviewApplications: ApplicationStatus[] = preferenceRows
  .filter(({ id }) => id !== 'DofusCompanion')
  .map(({ id, name, description }) => ({
    id,
    name,
    description,
    iconUrl: '',
    previewUrl: '',
    releaseStatus: 'Les actions sont disponibles dans le launcher Windows.',
    installed: false,
    installedVersion: null,
    latestVersion: null,
    downloadedVersion: null,
    canInstall: false,
    canLaunch: false,
    updateAvailable: false,
  }))

const isDesktop = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
const sharedData = ref<SharedDataStatus | null>(null)
const applications = ref<ApplicationStatus[]>(browserPreviewApplications)
const statusError = ref('')
const syncing = ref(false)
const syncMessage = ref('')
const syncError = ref('')
const loadingApplications = ref(false)
const applicationStatusError = ref('')
const applicationProgress = ref('')
const applicationProgressRatio = ref<number | null>(null)
const applicationError = ref('')
const busyApplicationId = ref('')
const launcherUpdateAvailable = ref(false)
const launcherUpdateVersion = ref('')
const launcherUpdateStatus = ref('')
const launcherUpdateError = ref('')
const launcherUpdatePercent = ref<number | null>(null)
const launcherUpdateDownloaded = ref(false)
const checkingLauncherUpdate = ref(false)
const downloadingLauncherUpdate = ref(false)
const installingLauncherUpdate = ref(false)
const settingsOpen = ref(false)
const previewedApplicationId = ref('')
const failedIconIds = ref<string[]>([])
const failedPreviewIds = ref<string[]>([])
const updatePreferences = ref<Record<string, UpdatePreferences>>(makeDefaultPreferences())
const currentTheme = ref<'light' | 'dark'>('dark')
let pendingLauncherUpdate: Update | null = null
let stopSyncListener: UnlistenFn | undefined
let stopApplicationListener: UnlistenFn | undefined
let previewTimer: ReturnType<typeof setTimeout> | undefined
let previewHideTimer: ReturnType<typeof setTimeout> | undefined
let automaticPolicyTimer: number | undefined
const downloadingApplications = new Set<string>()
const installingApplications = new Set<string>()
const queuedAutomaticInstalls = new Set<string>()
const restartAfterAutomaticInstall = new Set<string>()
let applyingAutomaticPolicies = false
let launcherDownloadBytes = 0
let launcherDownloadLength = 0

const catalogSummary = computed(() => {
  if (!isDesktop) return 'Les données communes sont gérées par l’application Windows.'
  if (!sharedData.value) return 'Lecture de l’état des données communes…'
  if (!sharedData.value.dataDirectoryExists) return 'Les données communes seront préparées au premier démarrage.'
  if (!sharedData.value.catalogAvailable) return 'Le catalogue commun attend sa première synchronisation.'
  return `${sharedData.value.itemCount.toLocaleString('fr-FR')} items · ${sharedData.value.recipeCount.toLocaleString('fr-FR')} recettes · ${sharedData.value.itemSetCount.toLocaleString('fr-FR')} panoplies`
})

const previewedApplication = computed(() =>
  applications.value.find((application) => application.id === previewedApplicationId.value) || null,
)
const launcherPreference = computed(() => updatePreferences.value.DofusCompanion)
const hasActivity = computed(() => syncing.value || Boolean(busyApplicationId.value) || downloadingLauncherUpdate.value || installingLauncherUpdate.value)
const activityLabel = computed(() => {
  if (installingLauncherUpdate.value) return 'Installation de la mise à jour du launcher…'
  if (downloadingLauncherUpdate.value) return launcherUpdateStatus.value
  if (busyApplicationId.value) return applicationProgress.value || 'Mise à jour d’une application…'
  if (syncing.value) return syncMessage.value || 'Synchronisation des données communes…'
  return ''
})
const activityPercent = computed(() => {
  if (downloadingLauncherUpdate.value || installingLauncherUpdate.value) return launcherUpdatePercent.value
  if (busyApplicationId.value) return applicationProgressRatio.value
  return null
})

function readPreferences() {
  const defaults = makeDefaultPreferences()
  try {
    const stored = JSON.parse(localStorage.getItem(UPDATE_PREFERENCES_KEY) || '{}') as Record<string, Partial<UpdatePreferences>>
    for (const { id } of preferenceRows) {
      const value = stored[id]
      if (!value) continue
      defaults[id] = {
        autoDownload: Boolean(value.autoDownload || value.autoInstall),
        autoInstall: Boolean(value.autoInstall),
        forceCloseBeforeInstall: Boolean(value.forceCloseBeforeInstall),
      }
    }
  } catch {
    // Keep safe, opt-in defaults if local settings are missing or unreadable.
  }
  updatePreferences.value = defaults
}

function savePreference(id: string, key: UpdatePreferenceKey, enabled: boolean) {
  const current = updatePreferences.value[id] || {
    autoDownload: false,
    autoInstall: false,
    forceCloseBeforeInstall: false,
  }
  updatePreferences.value = {
    ...updatePreferences.value,
    [id]: {
      autoDownload: key === 'autoDownload' ? enabled : current.autoDownload || enabled,
      autoInstall: key === 'autoInstall' ? enabled : current.autoInstall && enabled,
      forceCloseBeforeInstall: key === 'forceCloseBeforeInstall' ? enabled : current.forceCloseBeforeInstall,
    },
  }
  localStorage.setItem(UPDATE_PREFERENCES_KEY, JSON.stringify(updatePreferences.value))
  if (id === 'DofusCompanion' && key === 'autoDownload' && !enabled) {
    launcherUpdateStatus.value = launcherUpdateAvailable.value ? 'Mise à jour disponible.' : launcherUpdateStatus.value
  }
  if (id === 'DofusCompanion' && enabled && launcherUpdateAvailable.value) {
    if (updatePreferences.value.DofusCompanion.autoDownload && !launcherUpdateDownloaded.value) void downloadLauncherUpdate()
  }
  if (id !== 'DofusCompanion' && enabled) void processAutomaticPolicies()
}

function preference(id: string) {
  return updatePreferences.value[id] || {
    autoDownload: false,
    autoInstall: false,
    forceCloseBeforeInstall: false,
  }
}

function applyTheme(theme: 'light' | 'dark') {
  currentTheme.value = theme
  document.documentElement.dataset.theme = theme
  localStorage.setItem(THEME_KEY, theme)
}

function toggleTheme() {
  applyTheme(currentTheme.value === 'dark' ? 'light' : 'dark')
}

async function refreshSharedDataStatus() {
  if (!isDesktop) return
  statusError.value = ''
  try {
    sharedData.value = await invoke<SharedDataStatus>('get_shared_data_status')
  } catch (error) {
    statusError.value = String(error)
  }
}

async function refreshApplications() {
  if (!isDesktop || loadingApplications.value) return
  loadingApplications.value = true
  applicationStatusError.value = ''
  try {
    applications.value = await invoke<ApplicationStatus[]>('get_application_statuses')
  } catch (error) {
    applicationStatusError.value = String(error)
  } finally {
    loadingApplications.value = false
  }
}

async function refreshAllStatuses() {
  await Promise.all([refreshSharedDataStatus(), refreshApplications(), checkLauncherUpdate()])
  void processAutomaticPolicies()
}

function updateLauncherProgress(event: DownloadEvent) {
  if (event.event === 'Started') {
    launcherDownloadBytes = 0
    launcherDownloadLength = event.data.contentLength || 0
    launcherUpdatePercent.value = launcherDownloadLength ? 0 : null
  } else if (event.event === 'Progress') {
    launcherDownloadBytes += event.data.chunkLength || 0
    launcherUpdatePercent.value = launcherDownloadLength
      ? Math.min(99, Math.round((launcherDownloadBytes / launcherDownloadLength) * 100))
      : Math.min(95, Math.max(4, (launcherUpdatePercent.value || 0) + 3))
  } else if (event.event === 'Finished') {
    launcherUpdatePercent.value = 100
  }
}

async function downloadLauncherUpdate() {
  const update = pendingLauncherUpdate
  if (!update || launcherUpdateDownloaded.value || downloadingLauncherUpdate.value || installingLauncherUpdate.value) return
  downloadingLauncherUpdate.value = true
  launcherUpdateError.value = ''
  launcherUpdateStatus.value = `Téléchargement de la version ${update.version}…`
  try {
    await update.download(updateLauncherProgress)
    launcherUpdateDownloaded.value = true
    launcherUpdateStatus.value = `Version ${update.version} téléchargée.`
    if (launcherPreference.value.autoInstall) await installLauncherUpdate(true)
  } catch (error) {
    launcherUpdateError.value = String(error)
    launcherUpdateStatus.value = 'Le téléchargement a échoué.'
  } finally {
    downloadingLauncherUpdate.value = false
  }
}

async function checkLauncherUpdate() {
  if (!isDesktop || checkingLauncherUpdate.value || installingLauncherUpdate.value) return
  checkingLauncherUpdate.value = true
  launcherUpdateStatus.value = 'Vérification des mises à jour…'
  launcherUpdateError.value = ''
  try {
    const update = await check()
    if (pendingLauncherUpdate && pendingLauncherUpdate.version !== update?.version) {
      await pendingLauncherUpdate.close().catch(() => {})
      pendingLauncherUpdate = null
      launcherUpdatePercent.value = null
      launcherUpdateDownloaded.value = false
    }
    if (update && pendingLauncherUpdate !== update) {
      if (pendingLauncherUpdate?.version === update.version) {
        await update.close().catch(() => {})
      } else {
        pendingLauncherUpdate = update
      }
    }
    launcherUpdateAvailable.value = Boolean(update)
    launcherUpdateVersion.value = update?.version || ''
    launcherUpdateStatus.value = update
      ? `La version ${update.version} de DofusCompanion est disponible.`
      : 'DofusCompanion est à jour.'
    if (update && launcherPreference.value.autoDownload && !launcherUpdateDownloaded.value) await downloadLauncherUpdate()
  } catch {
    launcherUpdateAvailable.value = false
    launcherUpdateVersion.value = ''
    launcherUpdateStatus.value = 'La vérification sera disponible lorsque les releases seront publiées.'
  } finally {
    checkingLauncherUpdate.value = false
  }
}

async function installLauncherUpdate(alreadyDownloaded = false) {
  const update = pendingLauncherUpdate
  if (!update || installingLauncherUpdate.value) return
  if (!alreadyDownloaded && !launcherUpdateDownloaded.value) {
    await downloadLauncherUpdate()
    if (launcherPreference.value.autoInstall || !launcherUpdateDownloaded.value) return
  }
  installingLauncherUpdate.value = true
  launcherUpdateError.value = ''
  launcherUpdateStatus.value = 'Installation de la mise à jour et redémarrage…'
  try {
    await update.install()
  } catch (error) {
    launcherUpdateError.value = String(error)
    launcherUpdateStatus.value = 'L’installation a échoué.'
    installingLauncherUpdate.value = false
  }
}

async function deferLauncherUpdate() {
  if (installingLauncherUpdate.value || launcherPreference.value.autoInstall) return
  await pendingLauncherUpdate?.close().catch(() => {})
  pendingLauncherUpdate = null
  launcherUpdateAvailable.value = false
  launcherUpdateDownloaded.value = false
  launcherUpdatePercent.value = null
  launcherUpdateStatus.value = 'Mise à jour reportée.'
}

async function installApplication(application: ApplicationStatus) {
  if (!isDesktop || !application.canInstall || busyApplicationId.value || syncing.value) return
  busyApplicationId.value = application.id
  applicationProgress.value = `Préparation de ${application.name}…`
  applicationProgressRatio.value = null
  applicationError.value = ''
  try {
    await invoke('install_application', {
      applicationId: application.id,
      forceCloseIfRunning: preference(application.id).forceCloseBeforeInstall,
    })
    applicationProgress.value = `${application.name} est installée.`
    await refreshApplications()
  } catch (error) {
    applicationError.value = String(error)
  } finally {
    busyApplicationId.value = ''
    applicationProgressRatio.value = null
  }
}

async function installDownloadedApplication(application: ApplicationStatus, restartApplication: boolean) {
  if (!isDesktop || busyApplicationId.value || syncing.value || installingApplications.has(application.id)) return
  installingApplications.add(application.id)
  busyApplicationId.value = application.id
  applicationProgress.value = `Préparation de la mise à jour de ${application.name}…`
  applicationProgressRatio.value = null
  applicationError.value = ''
  try {
    await invoke('install_downloaded_application', {
      applicationId: application.id,
      restartApplication,
      forceCloseIfRunning: preference(application.id).forceCloseBeforeInstall,
    })
    queuedAutomaticInstalls.delete(application.id)
    restartAfterAutomaticInstall.delete(application.id)
    await refreshApplications()
  } catch (error) {
    applicationError.value = String(error)
    if (!String(error).includes('encore ouverte')) queuedAutomaticInstalls.delete(application.id)
  } finally {
    installingApplications.delete(application.id)
    busyApplicationId.value = ''
    applicationProgressRatio.value = null
    if (queuedAutomaticInstalls.size === 0 && automaticPolicyTimer) {
      clearInterval(automaticPolicyTimer)
      automaticPolicyTimer = undefined
    }
  }
}

async function launchApplication(application: ApplicationStatus) {
  if (!isDesktop || !application.canLaunch || busyApplicationId.value) return
  applicationError.value = ''
  try {
    await invoke('launch_application', { applicationId: application.id })
    applicationProgress.value = `${application.name} a été lancée.`
  } catch (error) {
    applicationError.value = String(error)
  }
}

async function activateApplication(application: ApplicationStatus) {
  if (application.canLaunch) await launchApplication(application)
  else if (application.canInstall) await installApplication(application)
}

async function processAutomaticPolicies() {
  if (!isDesktop || applyingAutomaticPolicies || busyApplicationId.value || syncing.value) return
  applyingAutomaticPolicies = true
  try {
    for (const application of applications.value) {
      const settings = preference(application.id)
      if (!application.installed || !application.updateAvailable || !application.latestVersion) continue
      let downloadedVersion = application.downloadedVersion
      if (settings.autoDownload && downloadedVersion !== application.latestVersion) {
        if (downloadingApplications.has(application.id)) continue
        downloadingApplications.add(application.id)
        busyApplicationId.value = application.id
        applicationProgress.value = `Téléchargement de la mise à jour de ${application.name}…`
        applicationProgressRatio.value = null
        try {
          await invoke<string>('download_application_update', { applicationId: application.id })
          downloadedVersion = application.latestVersion
          applications.value = applications.value.map((item) => item.id === application.id
            ? { ...item, downloadedVersion }
            : item)
        } catch (error) {
          applicationError.value = `${application.name} : ${String(error)}`
          continue
        } finally {
          downloadingApplications.delete(application.id)
          busyApplicationId.value = ''
        }
      }
      if (!settings.autoInstall || downloadedVersion !== application.latestVersion) continue

      const states = await invoke<ApplicationRunningState[]>('get_application_running_states')
      const running = states.find((state) => state.id === application.id)?.running ?? true
      if (running && !settings.forceCloseBeforeInstall) {
        queuedAutomaticInstalls.add(application.id)
        restartAfterAutomaticInstall.add(application.id)
        applicationProgress.value = `${application.name} sera mise à jour à sa fermeture.`
        if (!automaticPolicyTimer) {
          automaticPolicyTimer = window.setInterval(() => void processAutomaticPolicies(), 5000)
        }
      } else {
        await installDownloadedApplication(application, running)
      }
    }

    for (const id of [...queuedAutomaticInstalls]) {
      if (busyApplicationId.value) break
      const application = applications.value.find((item) => item.id === id)
      if (!application || !preference(id).autoInstall || application.downloadedVersion !== application.latestVersion) {
        queuedAutomaticInstalls.delete(id)
        restartAfterAutomaticInstall.delete(id)
        continue
      }
      const states = await invoke<ApplicationRunningState[]>('get_application_running_states')
      const running = states.find((state) => state.id === id)?.running ?? true
      if (!running) await installDownloadedApplication(application, restartAfterAutomaticInstall.has(id))
    }
  } catch (error) {
    applicationError.value = String(error)
  } finally {
    applyingAutomaticPolicies = false
  }
}

function receiveApplicationEvent(event: ApplicationInstallEvent) {
  const application = applications.value.find((item) => item.id === event.applicationId)
  const name = application?.name || event.applicationId
  if (event.total && event.total > 0 && event.done !== undefined && event.done !== null) {
    applicationProgressRatio.value = Math.min(100, Math.round((event.done / event.total) * 100))
    applicationProgress.value = `${name} : ${event.message} ${applicationProgressRatio.value} %`
  } else {
    applicationProgressRatio.value = null
    applicationProgress.value = `${name} : ${event.message}`
  }
}

function receiveSyncEvent(line: string) {
  let event: SyncEvent
  try {
    event = JSON.parse(line) as SyncEvent
  } catch {
    syncMessage.value = line
    return
  }
  if (event.kind === 'error') {
    syncError.value = event.message || 'La synchronisation a échoué.'
    syncMessage.value = ''
  } else if (event.kind === 'message') {
    syncMessage.value = event.message || 'Synchronisation en cours.'
  } else if (event.kind === 'endpoint') {
    syncMessage.value = `${event.endpoint || 'Données'} : ${Number(event.done || 0).toLocaleString('fr-FR')} / ${Number(event.total || 0).toLocaleString('fr-FR')}`
  } else if (event.kind === 'images' || event.kind === 'statIcons') {
    syncMessage.value = `${event.kind === 'images' ? 'Images' : 'Icônes'} : ${Number(event.done || 0).toLocaleString('fr-FR')} / ${Number(event.total || 0).toLocaleString('fr-FR')}`
  } else if (event.kind === 'complete') {
    syncMessage.value = event.changed ? 'Synchronisation terminée.' : 'Les données communes sont à jour.'
  }
}

async function synchronizeSharedData() {
  if (!isDesktop || syncing.value || busyApplicationId.value) return
  syncing.value = true
  syncError.value = ''
  syncMessage.value = 'Préparation du moteur commun.'
  try {
    await invoke('run_shared_sync_engine')
    await refreshSharedDataStatus()
  } catch (error) {
    syncError.value = String(error)
  } finally {
    syncing.value = false
  }
}

function schedulePreview(applicationId: string) {
  if (previewHideTimer) clearTimeout(previewHideTimer)
  if (previewTimer) clearTimeout(previewTimer)
  previewTimer = setTimeout(() => { previewedApplicationId.value = applicationId }, 430)
}

function showPreviewNow(applicationId: string) {
  if (previewTimer) clearTimeout(previewTimer)
  previewedApplicationId.value = applicationId
}

function hidePreviewSoon() {
  if (previewTimer) clearTimeout(previewTimer)
  if (previewHideTimer) clearTimeout(previewHideTimer)
  previewHideTimer = setTimeout(() => { previewedApplicationId.value = '' }, 170)
}

function keepPreviewOpen() {
  if (previewHideTimer) clearTimeout(previewHideTimer)
}

function markIconUnavailable(applicationId: string) {
  if (!failedIconIds.value.includes(applicationId)) failedIconIds.value.push(applicationId)
}

function markPreviewUnavailable(applicationId: string) {
  if (!failedPreviewIds.value.includes(applicationId)) failedPreviewIds.value.push(applicationId)
}

function applicationState(application: ApplicationStatus) {
  if (busyApplicationId.value === application.id || downloadingApplications.has(application.id)) return 'En cours'
  if (!application.latestVersion) return application.installed ? 'Release indisponible' : 'Indisponible'
  if (!application.installed && application.canInstall) return 'À installer'
  if (application.updateAvailable) return 'Mise à jour disponible'
  if (application.installed) return 'À jour'
  return 'Indisponible'
}

function applicationMarkerClass(application: ApplicationStatus) {
  if (busyApplicationId.value === application.id || downloadingApplications.has(application.id)) return 'is-busy'
  if (!application.latestVersion) return 'is-unknown'
  if (!application.installed && application.canInstall) return 'is-install'
  if (application.updateAvailable) return 'is-update'
  return 'is-current'
}

onMounted(async () => {
  readPreferences()
  const savedTheme = localStorage.getItem(THEME_KEY)
  const systemTheme = window.matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark'
  currentTheme.value = savedTheme === 'light' || savedTheme === 'dark' ? savedTheme : systemTheme
  document.documentElement.dataset.theme = currentTheme.value

  if (!isDesktop) return
  const [stopSync, stopApplication] = await Promise.all([
    listen<string>('shared-sync-event', (event) => receiveSyncEvent(event.payload)),
    listen<ApplicationInstallEvent>('application-install-event', (event) => receiveApplicationEvent(event.payload)),
  ])
  stopSyncListener = stopSync
  stopApplicationListener = stopApplication
  await Promise.all([refreshSharedDataStatus(), refreshApplications(), checkLauncherUpdate()])
  await synchronizeSharedData()
  void processAutomaticPolicies()
})

onBeforeUnmount(() => {
  stopSyncListener?.()
  stopApplicationListener?.()
  if (previewTimer) clearTimeout(previewTimer)
  if (previewHideTimer) clearTimeout(previewHideTimer)
  if (automaticPolicyTimer) clearInterval(automaticPolicyTimer)
  if (!installingLauncherUpdate.value) void pendingLauncherUpdate?.close().catch(() => {})
})
</script>

<template>
  <main class="launcher-shell">
    <header class="launcher-header">
      <div class="brand-lockup">
        <div class="brand-mark" aria-hidden="true">DC</div>
        <div>
          <h1 class="text-heading">DofusCompanion</h1>
          <p class="text-body launcher-subtitle">Vos outils DOFUS, réunis au même endroit</p>
        </div>
      </div>
      <div class="header-actions">
        <DcAction variant="icon" :aria-label="currentTheme === 'dark' ? 'Passer au thème clair' : 'Passer au thème sombre'" :title="currentTheme === 'dark' ? 'Passer au thème clair' : 'Passer au thème sombre'" @click="toggleTheme">
          <svg v-if="currentTheme === 'dark'" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="3.5"/><path d="M12 2v2m0 16v2M4.93 4.93l1.42 1.42m11.3 11.3 1.42 1.42M2 12h2m16 0h2M4.93 19.07l1.42-1.42m11.3-11.3 1.42-1.42"/></svg>
          <svg v-else viewBox="0 0 24 24" aria-hidden="true"><path d="M20.2 15.1A8.4 8.4 0 0 1 8.9 3.8 8.5 8.5 0 1 0 20.2 15.1Z"/></svg>
        </DcAction>
        <DcAction variant="icon" aria-label="Ouvrir les paramètres" title="Paramètres" @click="settingsOpen = true">
          <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="3"/><path d="m19.4 15 .1.1a1.7 1.7 0 0 1-2.4 2.4l-.1-.1a1.7 1.7 0 0 0-2.9 1.2v.2a1.7 1.7 0 0 1-3.4 0v-.2a1.7 1.7 0 0 0-2.9-1.2l-.1.1a1.7 1.7 0 0 1-2.4-2.4l.1-.1A1.7 1.7 0 0 0 4.2 12h-.2a1.7 1.7 0 0 1 0-3.4h.2a1.7 1.7 0 0 0 1.2-2.9l-.1-.1a1.7 1.7 0 0 1 2.4-2.4l.1.1a1.7 1.7 0 0 0 2.9-1.2v-.2a1.7 1.7 0 0 1 3.4 0v.2a1.7 1.7 0 0 0 2.9 1.2l.1-.1a1.7 1.7 0 0 1 2.4 2.4l-.1.1a1.7 1.7 0 0 0 1.2 2.9h.2a1.7 1.7 0 0 1 0 3.4h-.2a1.7 1.7 0 0 0-1.2 2.9Z"/></svg>
        </DcAction>
        <DcAction variant="text" density="dense" :disabled="!isDesktop || loadingApplications" aria-label="Actualiser les applications et le launcher" @click="refreshAllStatuses">
          Actualiser
        </DcAction>
      </div>
    </header>

    <section class="shared-data-wrap" aria-label="État des données communes">
      <DcFrostPanel class="shared-data-panel">
        <div class="data-orbit" :class="{ 'is-ready': sharedData?.catalogAvailable, 'is-syncing': syncing }" aria-hidden="true"><span /></div>
        <div class="shared-data-copy">
          <p class="eyebrow">Données partagées</p>
          <p class="data-summary">{{ syncing ? syncMessage : catalogSummary }}</p>
          <p v-if="syncError || statusError" class="error-message small-message" role="alert">{{ syncError || statusError }}</p>
          <p v-else-if="syncMessage && !syncing" class="small-message" aria-live="polite">{{ syncMessage }}</p>
        </div>
        <DcAction variant="text" density="dense" :disabled="!isDesktop || syncing || Boolean(busyApplicationId)" @click="synchronizeSharedData">
          {{ syncing ? 'Synchronisation…' : 'Synchroniser' }}
        </DcAction>
      </DcFrostPanel>
    </section>

    <section class="apps-area" aria-labelledby="applications-heading" @mouseenter="keepPreviewOpen" @mouseleave="hidePreviewSoon">
      <div class="apps-heading">
        <div>
          <p class="eyebrow">Bibliothèque</p>
          <h2 id="applications-heading" class="section-title">Applications</h2>
        </div>
        <p v-if="loadingApplications" class="small-message" aria-live="polite">Vérification…</p>
      </div>

      <Transition name="preview-fade">
        <DcFrostPanel v-if="previewedApplication" as="article" class="preview-card" @mouseenter="keepPreviewOpen" @mouseleave="hidePreviewSoon">
          <div class="preview-image-wrap">
            <img
              v-if="isDesktop && !failedPreviewIds.includes(previewedApplication.id)"
              class="preview-image"
              :src="previewedApplication.previewUrl"
              :alt="`Aperçu de ${previewedApplication.name}`"
              @error="markPreviewUnavailable(previewedApplication.id)"
            >
            <div v-else class="preview-placeholder">
              <span class="preview-placeholder-mark">{{ previewedApplication.name.slice(0, 2) }}</span>
              <span>Capture de présentation à venir</span>
            </div>
          </div>
          <div class="preview-copy">
            <div class="preview-title-row">
              <div>
                <h3 class="text-data">{{ previewedApplication.name }}</h3>
                <p class="text-body">{{ previewedApplication.description }}</p>
              </div>
              <span class="state-pill" :class="applicationMarkerClass(previewedApplication)"><span class="state-dot" />{{ applicationState(previewedApplication) }}</span>
            </div>
            <p class="preview-description">{{ previewedApplication.releaseStatus }}</p>
            <p class="preview-description">Les mises à jour et les données de cette application sont gérées par DofusCompanion.</p>
            <div class="preview-actions">
              <DcAction
                v-if="previewedApplication.updateAvailable && previewedApplication.canInstall"
                variant="text"
                density="dense"
                :disabled="!isDesktop || Boolean(busyApplicationId) || syncing"
                @click="previewedApplication.downloadedVersion === previewedApplication.latestVersion ? installDownloadedApplication(previewedApplication, false) : installApplication(previewedApplication)"
              >
                Mettre à jour
              </DcAction>
              <DcAction v-else variant="text" density="dense" :disabled="!isDesktop || (!previewedApplication.canLaunch && !previewedApplication.canInstall)" @click="activateApplication(previewedApplication)">
                {{ previewedApplication.canLaunch ? 'Ouvrir' : previewedApplication.canInstall ? 'Installer' : 'Indisponible' }}
              </DcAction>
            </div>
          </div>
        </DcFrostPanel>
      </Transition>

      <div class="application-grid" role="list" aria-label="Applications installées ou disponibles">
        <div v-for="application in applications" :key="application.id" class="application-slot" role="listitem">
          <button
            class="application-button"
            type="button"
            :disabled="(isDesktop && !application.canLaunch && !application.canInstall) || Boolean(busyApplicationId) || syncing"
            :aria-label="`${application.name} : ${applicationState(application)}. ${application.canLaunch ? 'Ouvrir' : 'Installer'}`"
            :title="`${application.name} · ${applicationState(application)}`"
            @mouseenter="schedulePreview(application.id)"
            @focus="showPreviewNow(application.id)"
            @blur="hidePreviewSoon"
            @click="activateApplication(application)"
          >
            <span class="app-icon-frame">
              <img v-if="isDesktop && !failedIconIds.includes(application.id)" class="app-icon" :src="application.iconUrl" :alt="''" @error="markIconUnavailable(application.id)">
              <span v-else class="app-icon-fallback" aria-hidden="true">{{ application.name.slice(0, 2) }}</span>
              <span class="state-marker" :class="applicationMarkerClass(application)" aria-hidden="true"><span class="state-dot" /></span>
            </span>
            <span class="app-label">{{ application.name }}</span>
          </button>
        </div>
      </div>
      <p v-if="applicationStatusError" class="error-message small-message" role="alert">{{ applicationStatusError }}</p>
      <p v-if="applicationError" class="error-message small-message" role="alert">{{ applicationError }}</p>
    </section>

    <DcFrostPanel v-if="launcherUpdateAvailable || launcherUpdateError" class="launcher-update-panel" aria-live="polite">
      <span class="update-ring" aria-hidden="true"><span /></span>
      <div class="launcher-update-copy">
        <p class="eyebrow">DofusCompanion {{ launcherUpdateVersion ? `· ${launcherUpdateVersion}` : '' }}</p>
        <p class="data-summary">{{ launcherUpdateStatus }}</p>
        <p v-if="launcherUpdateError" class="error-message small-message" role="alert">{{ launcherUpdateError }}</p>
      </div>
      <div v-if="launcherUpdateAvailable" class="launcher-update-actions">
        <DcAction
          variant="text"
          density="dense"
          :disabled="checkingLauncherUpdate || downloadingLauncherUpdate || installingLauncherUpdate || syncing || Boolean(busyApplicationId)"
          @click="installLauncherUpdate(false)"
        >
          {{ installingLauncherUpdate ? 'Installation…' : launcherUpdateDownloaded ? 'Installer et redémarrer' : 'Télécharger et installer' }}
        </DcAction>
        <DcAction v-if="!launcherPreference.autoInstall" variant="text" density="dense" :disabled="downloadingLauncherUpdate || installingLauncherUpdate" @click="deferLauncherUpdate">Plus tard</DcAction>
      </div>
    </DcFrostPanel>

    <div v-if="hasActivity" class="activity-bar" role="status" aria-live="polite">
      <div class="activity-copy">{{ activityLabel }}</div>
      <div class="activity-track"><span :class="{ 'is-indeterminate': activityPercent === null }" :style="activityPercent === null ? {} : { width: `${activityPercent}%` }" /></div>
    </div>

    <Transition name="modal-fade">
      <div v-if="settingsOpen" class="modal-backdrop" @click.self="settingsOpen = false">
        <DcFrostPanel as="section" class="settings-dialog" role="dialog" aria-modal="true" aria-labelledby="settings-title" @keydown.esc="settingsOpen = false">
          <header class="settings-header">
            <div>
              <p class="eyebrow">Préférences</p>
              <h2 id="settings-title" class="section-title">Mises à jour</h2>
            </div>
            <DcAction variant="icon" aria-label="Fermer les paramètres" @click="settingsOpen = false">
              <svg viewBox="0 0 24 24" aria-hidden="true"><path d="m6 6 12 12M18 6 6 18"/></svg>
            </DcAction>
          </header>
          <p class="settings-intro">Choisis le comportement de chaque application. Tu peux autoriser la fermeture forcée avant une mise à jour pour les applications gérées; le launcher redémarre automatiquement après sa propre mise à jour.</p>
          <div class="settings-list">
            <div v-for="row in preferenceRows" :key="row.id" class="settings-row">
              <div class="settings-app-copy">
                <h3 class="text-data">{{ row.name }}</h3>
                <p class="small-message">{{ row.description }}</p>
              </div>
              <label class="preference-check">
                <input type="checkbox" :checked="preference(row.id).autoDownload" @change="savePreference(row.id, 'autoDownload', ($event.target as HTMLInputElement).checked)">
                <span>Télécharger</span>
              </label>
              <label class="preference-check">
                <input type="checkbox" :checked="preference(row.id).autoInstall" @change="savePreference(row.id, 'autoInstall', ($event.target as HTMLInputElement).checked)">
                <span>Installer automatiquement</span>
              </label>
              <label v-if="row.id !== 'DofusCompanion'" class="preference-check" :title="'Tente d’abord une fermeture normale, puis force l’arrêt si nécessaire.'">
                <input type="checkbox" :checked="preference(row.id).forceCloseBeforeInstall" @change="savePreference(row.id, 'forceCloseBeforeInstall', ($event.target as HTMLInputElement).checked)">
                <span>Forcer la fermeture</span>
              </label>
            </div>
          </div>
          <p class="settings-footnote">Si cette option est cochée, le launcher tente une fermeture normale, attend 5 secondes puis force l’arrêt de l’application et de ses sous-processus; si elle était ouverte, il la relance après la mise à jour. Tout travail non enregistré peut être perdu. La première installation reste manuelle et les mises à jour sont vérifiées par signature.</p>
        </DcFrostPanel>
      </div>
    </Transition>
  </main>
</template>
