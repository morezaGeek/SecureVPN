export interface VpnState {
    status: 'disconnected' | 'connecting' | 'connected' | 'disconnecting' | 'error'
    profile: any | null
    stats: {
        uploadSpeed: number
        downloadSpeed: number
        totalUploaded: number
        totalDownloaded: number
        connectedTime: number
        privateIp: string
        publicIp: string
        mtu?: number
        transportProtocol?: 'TCP' | 'UDP/DTLS'
        activeCore?: string
        connectionMode?: 'vpn' | 'proxy'
    }
}

export interface VpnLog {
    level: 'info' | 'warning' | 'error' | 'debug'
    message: string
    timestamp: number
}

export interface UpdateInfo { version: string }
export interface UpdateProgress { downloaded: number; total: number; phase: 'downloading' | 'installing' }

export type CoreId = 'singbox' | 'xray'
export interface CoreStatusInfo {
    core: CoreId
    currentVersion: string | null
    latestVersion: string | null
    updateAvailable: boolean
    assetSize: number | null
    error?: string | null
}
export interface CoreUpdatesReport {
    singbox: CoreStatusInfo
    xray: CoreStatusInfo
    checkedAt: number
}
export type CoreUpdatePhase = 'downloading' | 'verifying' | 'extracting' | 'installing'
export interface CoreUpdateProgress {
    core: CoreId
    downloaded: number
    total: number
    phase: CoreUpdatePhase
}
export interface CoreInstallResult {
    core: CoreId
    version: string
    disconnectedVpn: boolean
}

export interface RulesStatusReport {
    currentVersion: string | null
    currentUpdatedAt: string | null
    latestVersion: string | null
    latestUpdatedAt: string | null
    updateAvailable: boolean
    rulesCount: number
    source: string
    usingUpdatedRules: boolean
    error?: string | null
    checkedAt: number
}
export type RulesUpdatePhase = 'downloading' | 'verifying' | 'installing'
export interface RulesUpdateProgress {
    completed: number
    total: number
    currentFile: string
    phase: RulesUpdatePhase
}
export interface RulesInstallResult {
    version: string
    updatedAt: string
    fileCount: number
    totalBytes: number
}

export type HotspotLifecycleState = 'stopped' | 'starting' | 'running' | 'stopping' | 'failed'
export type HotspotBand = 'auto' | '2.4' | '5'
export type HotspotSharingMode = 'lan-to-wifi' | 'wifi-repeater' | 'wifi-idle' | 'no-wifi'

export interface HotspotStartConfig {
    ssid: string
    password: string
    band?: HotspotBand
    adapterId?: string | null
}

export interface HotspotAdapter {
    id: string
    name: string
    description: string
    status: string
}

export interface HotspotClient {
    mac: string
    hosts: string[]
}

export interface HotspotStatus {
    state: HotspotLifecycleState
    ssid: string
    band: string
    sharingMode?: HotspotSharingMode
    internetAdapter?: string | null
    uplinkAdapter?: string | null
    apAdapter?: string | null
    gateway?: string | null
    clients: number
    maxClients: number
    devices: HotspotClient[]
    message?: string | null
    updatedAt: number
}

export interface HotspotPrerequisites {
    supported: boolean
    hasWifiAdapter: boolean
    wifiAdapters: HotspotAdapter[]
    sharingMode: HotspotSharingMode
    internetAdapter?: string | null
    uplinkAdapter?: string | null
    uplinkReady: boolean
    tetheringCapability: string
    externalHotspotActive: boolean
    serviceAvailable: boolean
    note?: string | null
}

export interface HotspotDiagStatus {
    enabled: boolean
    logPath: string | null
    logsDir: string
    entryCount: number
    startedAt: string | null
}

export interface HotspotDiagExportResult {
    path: string
    bytes: number
    entryCount: number
}

export interface ElectronAPI {
    checkUpdate: () => Promise<UpdateInfo | null>
    installUpdate: () => Promise<void>
    onUpdateProgress: (callback: (progress: UpdateProgress) => void) => Promise<() => void>
    checkCoreUpdates?: () => Promise<CoreUpdatesReport>
    installCoreUpdate?: (core: CoreId) => Promise<CoreInstallResult>
    onCoreUpdateProgress?: (callback: (progress: CoreUpdateProgress) => void) => Promise<() => void>
    getRulesStatus?: () => Promise<RulesStatusReport>
    checkRulesUpdates?: () => Promise<RulesStatusReport>
    installRulesUpdate?: () => Promise<RulesInstallResult>
    onRulesUpdateProgress?: (callback: (progress: RulesUpdateProgress) => void) => Promise<() => void>
    minimize: () => Promise<void>
    setMinimizeToTrayOnly?: (enabled: boolean) => Promise<void>
    maximize: () => Promise<void>
    close: () => Promise<void>
    getAutostart?: () => Promise<{ enabled: boolean; launchedAtBoot: boolean }>
    setAutostart?: (enabled: boolean) => Promise<{ enabled: boolean; method: string }>
    getVpnState: () => Promise<VpnState>
    getCoreVersions?: () => Promise<{ singbox: string | null; xray: string | null }>
    connect: (profile: any) => Promise<{ success: boolean; error?: string }>
    disconnect: () => Promise<{ success: boolean; error?: string }>
    setSmartFailover?: (enabled: boolean) => Promise<void>
    probeFailoverCandidates?: (candidates: any[]) => Promise<{
        cancelled: boolean
        pausedTun: boolean
        bestProfileId: string | null
        latency: number
        tested?: number
    }>
    onFailoverTriggered?: (callback: (payload: {
        session: number
        profileId: string
        profileName: string
        reason: string
        detail?: string
    }) => void) => void | (() => void)
    fetchOpenConnectGroups?: (serverAddress: string, port: number, skipCertificateVerification?: boolean) => Promise<{
        success: boolean
        groups: Array<{ value: string; label: string; selected?: boolean }>
        promptMessage?: string
        error?: string
    }>
    isElevated: () => Promise<boolean>
    testLatency: () => Promise<{ success: boolean; latency: number; error?: string }>
    testServerPing: () => Promise<{ success: boolean; latency: number; error?: string }>
    tcpPing: (host: string, port: number) => Promise<{ success: boolean; latency: number; error?: string }>
    httpPing: (host: string, port: number, tls?: boolean, sni?: string) => Promise<{ success: boolean; latency: number; error?: string }>
    testProfileRealDelay: (profile: any, testUrl?: string, requestId?: string) => Promise<{ success: boolean; latency: number; error?: string }>
    cancelPingTests: () => Promise<void>
    batchRealDelay: (profiles: any[], testUrl?: string, requestId?: string) => Promise<Record<string, number>>
    showSaveDialog: (options: {
        title?: string
        defaultPath?: string
        filters?: Array<{ name: string; extensions: string[] }>
    }) => Promise<{ canceled: boolean; filePath?: string }>
    showOpenDialog: (options: {
        title?: string
        filters?: Array<{ name: string; extensions: string[] }>
        properties?: string[]
    }) => Promise<{ canceled: boolean; filePaths?: string[] }>
    writeFile: (filePath: string, content: string) => Promise<{ success: boolean; error?: string }>
    readFile: (filePath: string) => Promise<{ success: boolean; content?: string; error?: string }>
    fetchSubscription: (url: string) => Promise<{ success: boolean; headers?: Record<string, string>; content?: string; error?: string }>
    fetchOriginalIp: () => Promise<string>
    listRunningApps?: () => Promise<string[]>
    getLocalLanIps?: () => Promise<string[]>
    getHotspotStatus?: () => Promise<HotspotStatus>
    listHotspotAdapters?: () => Promise<HotspotAdapter[]>
    checkHotspotPrerequisites?: () => Promise<HotspotPrerequisites>
    startHotspot?: (config: HotspotStartConfig) => Promise<HotspotStatus>
    stopHotspot?: () => Promise<HotspotStatus>
    onHotspotStatusChanged?: (callback: (status: HotspotStatus) => void) => void | (() => void)
    getHotspotDiagnosticsStatus?: () => Promise<HotspotDiagStatus>
    setHotspotDiagnosticsEnabled?: (enabled: boolean) => Promise<HotspotDiagStatus>
    exportHotspotDiagnosticsLog?: (destPath: string) => Promise<HotspotDiagExportResult>
    openHotspotDiagnosticsFolder?: () => Promise<void>
    getUsageHistory?: () => Promise<{
        days: Array<{ date: string; rx: number; tx: number; sessions: number; durationSec: number }>
        totals: {
            todayRx: number; todayTx: number
            weekRx: number; weekTx: number
            monthRx: number; monthTx: number
            allRx: number; allTx: number
            allSessions: number; allDurationSec: number
        }
    }>
    clearUsageHistory?: () => Promise<void>
    onVpnStateChanged: (callback: (state: VpnState) => void) => void | (() => void)
    onVpnLog?: (callback: (log: VpnLog) => void) => void
    onPingResult?: (callback: (result: { profileId: string; latency: number; mode: string; requestId?: string }) => void) => void
    onTrayConnect: (callback: () => void) => void
    onTrayDisconnect: (callback: () => void) => void
    onTraySelectProfile?: (callback: (profileId: string) => void) => void
    updateTrayMenu?: (profiles: any[], isConnected: boolean, currentProfileId?: string) => Promise<void>
    openExternal?: (url: string) => Promise<void>
}

declare global {
    interface Window {
        electronAPI?: ElectronAPI
    }
}
