import { createContext, useContext, useState, useEffect, useCallback, useMemo, useRef, ReactNode } from 'react'
import { VpnProfile, ConnectionState, ConnectionStats, ConnectionLog, AppSettings, createDefaultSettings, VpnSubscription, createDefaultProfile, withEffectiveXhttpMode, OpenConnectAuthGroup, OpenConnectGroupPrompt, FailoverNotice, generateHotspotPassword } from '../types'
import type { HotspotStartConfig, HotspotStatus } from '../types/electron'

const DEFAULT_HOTSPOT_STATUS: HotspotStatus = {
    state: 'stopped',
    ssid: '',
    band: 'auto',
    sharingMode: 'wifi-idle',
    internetAdapter: null,
    uplinkAdapter: null,
    apAdapter: null,
    gateway: null,
    clients: 0,
    maxClients: 8,
    devices: [],
    message: null,
    updatedAt: 0
}

interface VpnContextType {
    // Connection state
    connectionState: ConnectionState
    currentProfile: VpnProfile | null
    stats: ConnectionStats
    originalIp: string | null
    failoverNotice: FailoverNotice | null
    failoverProbing: boolean
    switchBackFromFailover: () => Promise<void>
    dismissFailoverNotice: () => void

    // OpenConnect group prompt
    openConnectGroupPrompt: OpenConnectGroupPrompt | null
    isFetchingOpenConnectGroups: boolean
    confirmOpenConnectGroup: (group: OpenConnectAuthGroup) => Promise<void>
    cancelOpenConnectGroup: () => void

    // Profiles
    profiles: VpnProfile[]
    addProfile: (profile: VpnProfile) => void
    updateProfile: (profile: VpnProfile) => void
    deleteProfile: (id: string) => void
    selectProfile: (profile: VpnProfile) => void

    // Subscriptions
    subscriptions: VpnSubscription[]
    addSubscription: (url: string, name?: string) => Promise<void>
    updateSubscription: (sub: VpnSubscription) => void
    deleteSubscription: (id: string) => void
    refreshSubscription: (id: string, directSub?: VpnSubscription) => Promise<void>
    refreshingSubIds: string[]

    // Connection actions
    connect: (overrideProfile?: VpnProfile) => Promise<void>
    disconnect: () => Promise<void>
    testAllPings: (mode?: 'tcp' | 'http' | 'real', profileIds?: string[]) => Promise<void>
    testSingleProfile: (profileId: string, mode?: 'tcp' | 'http' | 'real') => Promise<void>
    cancelPings: () => Promise<void>
    pingProgress: { done: number; total: number }
    clearPings: () => void
    isTestingPings: boolean
    testingProfileIds: string[]

    // Logs
    logs: ConnectionLog[]
    addLog: (log: Omit<ConnectionLog, 'id' | 'timestamp'>) => void
    clearLogs: () => void

    // Settings
    settings: AppSettings
    updateSettings: (settings: Partial<AppSettings>) => Promise<boolean>

    // Wi-Fi VPN Hotspot
    hotspotStatus: HotspotStatus
    startHotspot: (config: HotspotStartConfig) => Promise<HotspotStatus>
    stopHotspot: () => Promise<HotspotStatus>
}

const VpnContext = createContext<VpnContextType | null>(null)

export function useVpn() {
    const context = useContext(VpnContext)
    if (!context) {
        throw new Error('useVpn must be used within VpnProvider')
    }
    return context
}

interface VpnProviderProps {
    children: ReactNode
}

export function VpnProvider({ children }: VpnProviderProps) {
    const [connectionState, setConnectionState] = useState<ConnectionState>('disconnected')
    const [currentProfile, setCurrentProfile] = useState<VpnProfile | null>(null)
    const [originalIp, setOriginalIp] = useState<string | null>(null)
    const [failoverNotice, setFailoverNotice] = useState<FailoverNotice | null>(null)
    const [failoverProbing, setFailoverProbing] = useState(false)
    const failoverInProgressRef = useRef(false)
    const handleFailoverTriggeredRef = useRef<(payload: { session: number; profileId: string; profileName: string; reason: string; detail?: string }) => Promise<void>>(async () => {})
    const [stats, setStats] = useState<ConnectionStats>({
        uploadSpeed: 0,
        downloadSpeed: 0,
        totalUploaded: 0,
        totalDownloaded: 0,
        connectedTime: 0,
        privateIp: '',
        publicIp: '',
        mtu: 1400
    })
    const [profiles, setProfiles] = useState<VpnProfile[]>([])
    const [subscriptions, setSubscriptions] = useState<VpnSubscription[]>([])
    const [refreshingSubIds, setRefreshingSubIds] = useState<string[]>([])
    const [isTestingPings, setIsTestingPings] = useState(false)
    const [testingProfileIds, setTestingProfileIds] = useState<string[]>([])
    const [pingProgress, setPingProgress] = useState({ done: 0, total: 0 })
    const pingRun = useRef<{ id: string; pending: Set<string>; total: number } | null>(null)
    const pingBusy = useRef(false)
    const cancellingPings = useRef<Promise<void> | null>(null)
    const acceptPing = useCallback((id: string, latency: number, mode: 'tcp' | 'http' | 'real', requestId: string) => {
        const run = pingRun.current
        if (!run || run.id !== requestId || !run.pending.delete(id)) return
        setProfiles(prev => prev.map(p => p.id === id ? { ...p, ping: latency, pingMode: mode } : p))
        setTestingProfileIds([...run.pending])
        setPingProgress({ done: run.total - run.pending.size, total: run.total })
    }, [])
    const subscriptionsRef = useRef<VpnSubscription[]>([])
    subscriptionsRef.current = subscriptions

    const currentProfileRef = useRef<VpnProfile | null>(null)
    currentProfileRef.current = currentProfile

    const profilesRef = useRef<VpnProfile[]>([])
    profilesRef.current = profiles

    const connectionStateRef = useRef<ConnectionState>(connectionState)
    connectionStateRef.current = connectionState

    const [logs, setLogs] = useState<ConnectionLog[]>([])
    const [settings, setSettings] = useState<AppSettings>(createDefaultSettings())
    const [hotspotStatus, setHotspotStatus] = useState<HotspotStatus>(DEFAULT_HOTSPOT_STATUS)
    const [loaded, setLoaded] = useState(false)
    const [openConnectGroupPrompt, setOpenConnectGroupPrompt] = useState<OpenConnectGroupPrompt | null>(null)
    const [isFetchingOpenConnectGroups, setIsFetchingOpenConnectGroups] = useState(false)
    const connectFlowIdRef = useRef(0)
    const pendingGroupFlowRef = useRef(false)
    const connectRef = useRef<(overrideProfile?: VpnProfile) => Promise<void>>(async () => {})
    const disconnectRef = useRef<() => Promise<void>>(async () => {})

    const settingsRef = useRef(settings)
    settingsRef.current = settings
    const pendingRouting = useRef<AppSettings | null>(null)
    const applyingRouting = useRef<Promise<boolean> | null>(null)

    // Load saved data on mount
    useEffect(() => {
        // Check storage version - clear profiles on upgrade to 1.0.6
        const STORAGE_VERSION = '1.0.6'
        const storedVersion = localStorage.getItem('vpn-storage-version')

        if (storedVersion !== STORAGE_VERSION) {
            // Clear old profiles on version upgrade - fresh start
            localStorage.removeItem('vpn-profiles')
            localStorage.setItem('vpn-storage-version', STORAGE_VERSION)
            console.log('Cleared old profiles for version upgrade to', STORAGE_VERSION)
        }

        const savedProfiles = localStorage.getItem('vpn-profiles')
        const savedSubscriptions = localStorage.getItem('vpn-subscriptions')
        const savedSettings = localStorage.getItem('vpn-settings')

        if (savedProfiles) {
            try {
                const restored: VpnProfile[] = JSON.parse(savedProfiles)
                setProfiles(restored)
                const selectedId = localStorage.getItem('vpn-selected-profile')
                setCurrentProfile(restored.find(p => p.id === selectedId) ||
                    restored.filter(p => (p.lastConnected || 0) > 0).sort((a, b) => (b.lastConnected || 0) - (a.lastConnected || 0))[0] || null)
            } catch (e) {
                console.error('Failed to load profiles:', e)
            }
        }

        if (savedSubscriptions) {
            try {
                setSubscriptions(JSON.parse(savedSubscriptions))
            } catch (e) {
                console.error('Failed to load subscriptions:', e)
            }
        }

        if (savedSettings) {
            try {
                const parsed = { ...createDefaultSettings(), ...JSON.parse(savedSettings) }
                if (!parsed.hotspotPassword || parsed.hotspotPassword.length < 8) {
                    parsed.hotspotPassword = generateHotspotPassword(10)
                }
                setSettings(parsed)
                if (parsed.hotspotDiagnostics) {
                    void window.electronAPI?.setHotspotDiagnosticsEnabled?.(true).catch(() => {})
                }
            } catch (e) {
                console.error('Failed to load settings:', e)
            }
        } else {
            setSettings(prev => ({
                ...prev,
                hotspotPassword: prev.hotspotPassword || generateHotspotPassword(10)
            }))
        }
        setLoaded(true)

        // Listen for VPN state changes from Electron
        if (window.electronAPI) {
            let eventRevision = 0
            const dispose = window.electronAPI.onVpnStateChanged((state) => {
                eventRevision++
                setConnectionState(state.status)
                if (state.profile) setCurrentProfile(state.profile)
                if (state.stats) setStats({ ...state.stats, mtu: state.stats.mtu || 1400 })
            })

            // Listen for VPN logs from main process
            window.electronAPI.onVpnLog?.((log) => {
                const newLog: ConnectionLog = {
                    id: crypto.randomUUID(),
                    profileId: currentProfile?.id || 'system',
                    profileName: currentProfile?.name || 'System',
                    timestamp: log.timestamp || Date.now(),
                    level: log.level || 'info',
                    message: log.message
                }
                setLogs(prev => [newLog, ...prev].slice(0, 1000))
            })

            window.electronAPI.onTrayConnect(() => {
                const target = currentProfileRef.current || profilesRef.current[0]
                if (target) void connectRef.current(target)
            })

            window.electronAPI.onTrayDisconnect(() => {
                void disconnectRef.current()
            })

            window.electronAPI.onTraySelectProfile?.((profileId: string) => {
                const target = profilesRef.current.find(p => p.id === profileId)
                if (!target) return
                if (connectionStateRef.current === 'connected' && currentProfileRef.current?.id === profileId) {
                    void disconnectRef.current()
                } else {
                    selectProfile(target)
                    void connectRef.current(target)
                }
            })

            const disposeFailover = window.electronAPI.onFailoverTriggered?.((payload) => {
                void handleFailoverTriggeredRef.current(payload)
            })

            const disposeHotspot = window.electronAPI.onHotspotStatusChanged?.((nextStatus) => {
                setHotspotStatus(nextStatus)
            })
            void window.electronAPI.getHotspotStatus?.().then(st => {
                if (st) setHotspotStatus(st)
            }).catch(() => {})

            window.electronAPI.onPingResult?.((res) => {
                if (res.requestId) acceptPing(res.profileId, res.latency, res.mode as any, res.requestId)
            })
            // Recover the service snapshot after WebView throttling, remount or a missed event.
            let disposed = false, busy = false
            const sync = async () => {
                if (busy || pendingGroupFlowRef.current || failoverInProgressRef.current || !window.electronAPI?.getVpnState) return
                busy = true
                const revision = eventRevision
                try {
                    const state = await window.electronAPI.getVpnState()
                    if (disposed || pendingGroupFlowRef.current || failoverInProgressRef.current || revision !== eventRevision) return
                    setConnectionState(state.status)
                    if (state.profile) setCurrentProfile(state.profile)
                    if (state.stats) setStats({ ...state.stats, mtu: state.stats.mtu || 1400 })
                } catch { /* Keep last known state if the service is temporarily unavailable. */ }
                finally { busy = false }
            }
            void sync()
            const interval = setInterval(sync, 1000)
            window.addEventListener('focus', sync)
            return () => {
                disposed = true
                clearInterval(interval)
                window.removeEventListener('focus', sync)
                if (typeof dispose === 'function') dispose()
                if (typeof disposeFailover === 'function') disposeFailover()
                if (typeof disposeHotspot === 'function') disposeHotspot()
            }
        }
    }, [])

    // Fetch & preserve real public IP at app level so tab switches never wipe it.
    useEffect(() => {
        if (originalIp || !window.electronAPI?.fetchOriginalIp) return
        if (connectionState !== 'disconnected' && connectionState !== 'connected') return

        let cancelled = false
        let retryTimer: ReturnType<typeof setTimeout> | null = null
        const retryDelays = connectionState === 'disconnected' ? [2500, 6000] : []
        let attempt = 0

        const runFetch = () => {
            window.electronAPI?.fetchOriginalIp?.().then(ip => {
                if (cancelled) return
                const trimmed = (ip || '').trim()
                if (trimmed) {
                    setOriginalIp(trimmed)
                    return
                }
                if (attempt < retryDelays.length && connectionStateRef.current === 'disconnected') {
                    const delay = retryDelays[attempt++]
                    retryTimer = setTimeout(runFetch, delay)
                }
            }).catch(() => {
                if (!cancelled && attempt < retryDelays.length && connectionStateRef.current === 'disconnected') {
                    const delay = retryDelays[attempt++]
                    retryTimer = setTimeout(runFetch, delay)
                }
            })
        }

        runFetch()
        return () => {
            cancelled = true
            if (retryTimer) clearTimeout(retryTimer)
        }
    }, [connectionState, originalIp])

    // Sync system tray menu whenever profiles or connection state changes
    useEffect(() => {
        if (window.electronAPI?.updateTrayMenu) {
            const isConnected = connectionState === 'connected'
            window.electronAPI.updateTrayMenu(profiles, isConnected, currentProfile?.id)
        }
    }, [profiles, connectionState, currentProfile])

    // Save profiles when changed
    useEffect(() => {
        if (loaded) localStorage.setItem('vpn-profiles', JSON.stringify(profiles))
    }, [profiles, loaded])

    useEffect(() => {
        if (!loaded) return
        if (currentProfile) localStorage.setItem('vpn-selected-profile', currentProfile.id)
        else localStorage.removeItem('vpn-selected-profile')
    }, [currentProfile?.id, loaded])

    // Save subscriptions when changed
    useEffect(() => {
        if (loaded) localStorage.setItem('vpn-subscriptions', JSON.stringify(subscriptions))
    }, [subscriptions, loaded])

    // Save settings when changed
    useEffect(() => {
        if (loaded) localStorage.setItem('vpn-settings', JSON.stringify(settings))
    }, [settings, loaded])

    const addLog = useCallback((log: Omit<ConnectionLog, 'id' | 'timestamp'>) => {
        const newLog: ConnectionLog = {
            ...log,
            id: crypto.randomUUID(),
            timestamp: Date.now()
        }
        setLogs(prev => [newLog, ...prev].slice(0, 1000))
    }, [])

    const clearLogs = useCallback(() => {
        setLogs([])
    }, [])

    const addProfile = useCallback((profile: VpnProfile) => {
        setProfiles(prev => [...prev, profile])
        addLog({
            profileId: profile.id,
            profileName: profile.name,
            level: 'info',
            message: `Profile "${profile.name}" created`
        })
    }, [])

    const updateProfile = useCallback((profile: VpnProfile) => {
        setProfiles(prev => prev.map(p => p.id === profile.id ? profile : p))
        // CRITICAL: Also update currentProfile if this is the currently selected profile
        // This ensures connect() uses the latest profile settings (e.g., bypassIranRoutes)
        if (currentProfile?.id === profile.id) {
            setCurrentProfile(profile)
        }
    }, [currentProfile])

    const deleteProfile = useCallback((id: string) => {
        setProfiles(prev => prev.filter(p => p.id !== id))
        if (currentProfile?.id === id) {
            setCurrentProfile(null)
        }
    }, [currentProfile])

    const selectProfile = useCallback((profile: VpnProfile) => {
        setCurrentProfile(profile)
    }, [])

    const refreshSubscription = useCallback(async (id: string, directSub?: VpnSubscription) => {
        if (!window.electronAPI) return
        const sub = directSub || subscriptionsRef.current.find(s => s.id === id)
        if (!sub) return

        setRefreshingSubIds(prev => prev.includes(id) ? prev : [...prev, id])

        try {
            const res = await window.electronAPI.fetchSubscription(sub.url)
            if (!res.success) throw new Error(res.error)

            const { parseSubscriptionData } = await import('../utils/linkParser')
            const parsed = parseSubscriptionData(res.content!, res.headers!, sub.url)

            // Update sub stats
            const updatedSub: VpnSubscription = {
                ...sub,
                name: (sub.name && sub.name !== 'New Subscription' && sub.name !== new URL(sub.url).hostname) ? sub.name : (parsed.name || sub.name),
                upload: parsed.upload,
                download: parsed.download,
                total: parsed.total,
                expire: parsed.expire,
                lastUpdated: Date.now()
            }
            setSubscriptions(prev => {
                const exists = prev.some(s => s.id === id)
                if (exists) {
                    return prev.map(s => s.id === id ? updatedSub : s)
                } else {
                    return [...prev, updatedSub]
                }
            })

            // Replace profiles
            setProfiles(prev => {
                const filtered = prev.filter(p => p.subscriptionId !== id)
                const previous = prev.filter(p => p.subscriptionId === id)
                const newProfiles = parsed.links.map(link => {
                    let oldIndex = previous.findIndex(p => p.protocol === link.protocol &&
                        p.serverAddress === link.config.address && p.port === link.config.port &&
                        (p.protocol === 'wireguard'
                            ? p.singboxConfig?.wgPublicKey === link.config.wgPublicKey
                            : p.singboxConfig?.uuid === link.config.uuid) &&
                        p.singboxConfig?.transport === link.config.transport &&
                        (p.singboxConfig?.path || '/') === (link.config.path || '/'))
                    if (oldIndex < 0) {
                        // Providers can renew credentials/addresses while keeping a server's name.
                        const candidates = previous.map((p, index) => ({ p, index })).filter(({ p }) =>
                            p.name === link.name && p.protocol === link.protocol && p.singboxConfig?.transport === link.config.transport)
                        if (candidates.length === 1) oldIndex = candidates[0].index
                    }
                    const old = oldIndex >= 0 ? previous.splice(oldIndex, 1)[0] : undefined
                    return {
                    ...createDefaultProfile(),
                    id: old?.id || crypto.randomUUID(),
                    name: link.name,
                    serverAddress: link.config.address,
                    protocol: link.protocol,
                    port: link.config.port,
                    singboxConfig: link.config,
                    subscriptionId: id,
                    xhttpModeOverride: link.config.transport === 'xhttp' ? old?.xhttpModeOverride : undefined,
                    createdAt: old?.createdAt || Date.now(),
                    lastConnected: old?.lastConnected,
                }})
                return [...filtered, ...newProfiles]
            })

            addLog({
                profileId: 'system',
                profileName: 'System',
                level: 'success',
                message: `Refreshed subscription: ${updatedSub.name}`
            })
        } catch (e) {
            addLog({
                profileId: 'system',
                profileName: 'System',
                level: 'error',
                message: `Failed to refresh subscription: ${e}`
            })
        } finally {
            setRefreshingSubIds(prev => prev.filter(item => item !== id))
        }
    }, [addLog])

    useEffect(() => {
        if (!loaded || connectionState !== 'disconnected') return
        setCurrentProfile(selected => selected ? profiles.find(p => p.id === selected.id) || null : null)
    }, [profiles, loaded, connectionState])

    // Auto-refresh subscriptions on startup once loaded
    const initialRefreshDone = useRef(false)
    useEffect(() => {
        if (!initialRefreshDone.current && subscriptions.length > 0) {
            initialRefreshDone.current = true
            subscriptions.forEach((sub, idx) => {
                setTimeout(() => {
                    refreshSubscription(sub.id, sub)
                }, idx * 300)
            })
        }
    }, [subscriptions, refreshSubscription])

    const addSubscription = useCallback(async (url: string, name: string = '') => {
        const id = crypto.randomUUID()
        const newSub: VpnSubscription = {
            id,
            name: name || 'New Subscription',
            url,
            upload: 0,
            download: 0,
            total: 0,
            expire: 0,
            lastUpdated: 0,
            createdAt: Date.now()
        }
        setSubscriptions(prev => [...prev, newSub])
        await refreshSubscription(id, newSub)
    }, [refreshSubscription])

    const updateSubscription = useCallback((sub: VpnSubscription) => {
        setSubscriptions(prev => prev.map(s => s.id === sub.id ? sub : s))
    }, [])

    const deleteSubscription = useCallback((id: string) => {
        setSubscriptions(prev => prev.filter(s => s.id !== id))
        setProfiles(prev => prev.filter(p => p.subscriptionId !== id))
    }, [])

    const cancelPings = useCallback(async () => {
        if (cancellingPings.current) return cancellingPings.current
        pingBusy.current = true
        pingRun.current = null // Ignore already queued results immediately.
        const cancellation = (async () => {
            try { await window.electronAPI?.cancelPingTests() }
            catch (e) { console.error('Cancel ping tests:', e) }
            finally {
                pingBusy.current = false
                setTestingProfileIds([])
                setIsTestingPings(false)
            }
        })()
        cancellingPings.current = cancellation
        try { await cancellation } finally { cancellingPings.current = null }
    }, [])

    const testAllPings = useCallback(async (mode: 'tcp' | 'http' | 'real' = 'real', profileIds?: string[]) => {
        const api = window.electronAPI
        if (!api || pingBusy.current) return
        const chosen = profileIds ? new Set(profileIds) : null
        const targets = profilesRef.current.filter(p => !chosen || chosen.has(p.id))
        if (!targets.length) return
        const requestId = crypto.randomUUID()
        const ids = new Set(targets.map(p => p.id))
        pingBusy.current = true
        pingRun.current = { id: requestId, pending: new Set(ids), total: ids.size }
        setIsTestingPings(true)
        setTestingProfileIds([...ids])
        setPingProgress({ done: 0, total: ids.size })
        setProfiles(prev => prev.map(p => ids.has(p.id) ? { ...p, ping: undefined, pingMode: undefined } : p))
        try {
            if (mode === 'real') {
                const force = settingsRef.current.forceXhttpStreamUp
                const vpnCore = settingsRef.current.vpnCore || 'auto'
                const results = await api.batchRealDelay(
                    targets.map(p => ({ ...withEffectiveXhttpMode(p, force), vpnCore })),
                    undefined,
                    requestId
                )
                for (const p of targets) acceptPing(p.id, results[p.id] ?? -1, (p.protocol === 'openconnect' || p.protocol === 'ikev2') ? 'tcp' : 'real', requestId)
            } else {
                for (let i = 0; i < targets.length && pingRun.current?.id === requestId; i += 4) {
                    await Promise.all(targets.slice(i, i + 4).map(async p => {
                        let ms = -1
                        try {
                            const result = mode === 'tcp'
                                ? await api.tcpPing(p.serverAddress, p.port)
                                : await api.httpPing(p.serverAddress, p.port, p.singboxConfig?.security === 'tls' || p.singboxConfig?.security === 'reality' || p.port === 443, p.singboxConfig?.sni || p.serverAddress)
                            if (result.success) ms = result.latency
                        } catch { /* Failed profiles retain an explicit timeout. */ }
                        acceptPing(p.id, ms, mode, requestId)
                    }))
                }
            }
        } catch (e) {
            console.error('Ping test failed:', e)
            for (const p of targets) acceptPing(p.id, -1, mode, requestId)
        } finally {
            // Cancellation/new runs own their state; old completions must not reset it.
            if (pingRun.current?.id === requestId) {
                pingRun.current = null
                pingBusy.current = false
                setTestingProfileIds([])
                setIsTestingPings(false)
            }
        }
    }, [acceptPing])

    const testSingleProfile = useCallback(async (profileId: string, mode: 'tcp' | 'http' | 'real' = 'real') => {
        await testAllPings(mode, [profileId])
    }, [testAllPings])

    const clearPings = useCallback(() => {
        void cancelPings()
        setProfiles(prev => prev.map(p => ({ ...p, ping: undefined, pingMode: undefined })))
    }, [cancelPings])

    const performConnect = useCallback(async (target: VpnProfile, flowId: number) => {
        if (connectFlowIdRef.current !== flowId) return
        pendingGroupFlowRef.current = false
        setIsFetchingOpenConnectGroups(false)
        setConnectionState('connecting')
        const groupSuffix = target.protocol === 'openconnect' && (target.openConnectGroupLabel || target.openConnectGroup)
            ? ` (Group: ${target.openConnectGroupLabel || target.openConnectGroup})`
            : ''
        addLog({
            profileId: target.id,
            profileName: target.name,
            level: 'info',
            message: `Connecting to ${target.serverAddress}${groupSuffix}...`
        })

        try {
            if (window.electronAPI) {
                const activeSettings = settingsRef.current
                // Use settings as the single authoritative source for split tunneling
                const isBypassActive = activeSettings.bypassIranRoutes === true
                const blockAds = activeSettings.blockAds === true
                const blockMalware = activeSettings.blockMalware === true
                const effective = withEffectiveXhttpMode(target, activeSettings.forceXhttpStreamUp)
                const singboxProtos = new Set(['vless', 'vmess', 'trojan', 'shadowsocks', 'hysteria2', 'tuic', 'anytls', 'wireguard'])
                const smartFailover = activeSettings.autoFailover === true && singboxProtos.has(effective.protocol)
                const chainEntryProfile = activeSettings.chainProxyProfileId
                    ? (() => {
                        const found = profilesRef.current.find(p =>
                            p.id === activeSettings.chainProxyProfileId &&
                            p.id !== effective.id &&
                            singboxProtos.has(p.protocol)
                        )
                        return found ? withEffectiveXhttpMode(found, activeSettings.forceXhttpStreamUp) : undefined
                    })()
                    : undefined
                const enrichedProfile = {
                    ...effective,
                    bypassIranRoutes: isBypassActive,
                    bypassPrivateIps: isBypassActive,
                    blockAds,
                    blockMalware,
                    killSwitch: activeSettings.killSwitch === true,
                    allowLan: activeSettings.allowLan === true,
                    lanProxyPort: activeSettings.lanProxyPort || 10808,
                    splitTunnelMode: activeSettings.splitTunnelMode || 'off',
                    splitTunnelApps: activeSettings.splitTunnelApps || [],
                    smartFailover,
                    tlsFragment: activeSettings.tlsFragment === true,
                    tlsFragmentPackets: activeSettings.tlsFragmentPackets || 'tlshello',
                    tlsFragmentLength: activeSettings.tlsFragmentLength || '10-50',
                    tlsFragmentInterval: activeSettings.tlsFragmentInterval || '10-20',
                    tlsFragmentFallbackDelay: activeSettings.tlsFragmentFallbackDelay || '500ms',
                    tlsRecordFragment: activeSettings.tlsRecordFragment === true,
                    chainEntryProfile,
                    bypassDomains: activeSettings.bypassDomains || [],
                    bypassIps: activeSettings.bypassIps || [],
                    tunnelDnsUrl: activeSettings.tunnelDnsUrl,
                    tunnelDnsFakeIp: activeSettings.tunnelDnsFakeIp,
                    preferIpv6: activeSettings.preferIpv6,
                    openConnectServerDns: activeSettings.openConnectServerDns,
                    vpnCore: activeSettings.vpnCore || 'auto',
                    connectionMode: activeSettings.connectionMode || 'vpn',
                    hotspotAutoStart: activeSettings.hotspotAutoStart === true,
                    hotspotConfig: (activeSettings.hotspotSsid && (activeSettings.hotspotPassword || '').length >= 8)
                        ? {
                            ssid: activeSettings.hotspotSsid,
                            password: activeSettings.hotspotPassword,
                            band: 'auto',
                            adapterId: activeSettings.hotspotAdapterId || null
                        }
                        : undefined,
                    singboxConfig: effective.singboxConfig ? {
                        ...effective.singboxConfig,
                        mtu: activeSettings.mtuSize, // Pass MTU from app settings
                        tunStack: activeSettings.tunStack, // Pass TUN Stack from app settings
                        bypassIranRoutes: isBypassActive,
                        bypassPrivateIps: isBypassActive,
                        blockAds,
                        blockMalware,
                        allowLan: activeSettings.allowLan === true,
                        lanProxyPort: activeSettings.lanProxyPort || 10808,
                        splitTunnelMode: activeSettings.splitTunnelMode || 'off',
                        splitTunnelApps: activeSettings.splitTunnelApps || [],
                        bypassDomains: activeSettings.bypassDomains || [],
                        bypassIps: activeSettings.bypassIps || []
                    } : undefined
                }
                const result = await window.electronAPI.connect(enrichedProfile)
                if (connectFlowIdRef.current !== flowId) return
                if (!result.success) {
                    throw new Error(result.error)
                }
                setConnectionState('connected')
            } else {
                // Demo mode for development
                await new Promise(resolve => setTimeout(resolve, 2000))
                if (connectFlowIdRef.current !== flowId) return
                setConnectionState('connected')
                setStats(prev => ({
                    ...prev,
                    privateIp: '10.0.0.' + Math.floor(Math.random() * 255),
                    connectedTime: Date.now()
                }))
            }

            addLog({
                profileId: target.id,
                profileName: target.name,
                level: 'success',
                message: 'Connected successfully'
            })

            // Update last connected
            updateProfile({ ...target, lastConnected: Date.now() })
        } catch (error) {
            if (connectFlowIdRef.current !== flowId) return
            setConnectionState('error')
            addLog({
                profileId: target.id,
                profileName: target.name,
                level: 'error',
                message: `Connection failed: ${error}`
            })
        }
    }, [updateProfile, addLog])

    const connect = useCallback(async (overrideProfile?: VpnProfile) => {
        const target = overrideProfile || currentProfileRef.current
        if (!target) return

        const flowId = ++connectFlowIdRef.current
        setOpenConnectGroupPrompt(null)
        setFailoverNotice(null)
        setFailoverProbing(false)
        failoverInProgressRef.current = false

        if (overrideProfile && overrideProfile.id !== currentProfileRef.current?.id) {
            setCurrentProfile(overrideProfile)
            localStorage.setItem('vpn-current-profile', overrideProfile.id)
        }

        if (target.protocol === 'openconnect' && window.electronAPI?.fetchOpenConnectGroups) {
            pendingGroupFlowRef.current = true
            setIsFetchingOpenConnectGroups(true)
            setConnectionState('connecting')
            addLog({
                profileId: target.id,
                profileName: target.name,
                level: 'info',
                message: `Checking OpenConnect groups on ${target.serverAddress}...`
            })

            try {
                const res = await window.electronAPI.fetchOpenConnectGroups(
                    target.serverAddress,
                    target.port,
                    target.skipCertificateVerification
                )
                if (connectFlowIdRef.current !== flowId) return
                setIsFetchingOpenConnectGroups(false)

                if (res.success && Array.isArray(res.groups) && res.groups.length >= 2) {
                    const matchedSaved = res.groups.find(g =>
                        (target.openConnectGroup && (g.value === target.openConnectGroup || g.label === target.openConnectGroup)) ||
                        (target.openConnectGroupLabel && g.label === target.openConnectGroupLabel)
                    )
                    const serverDefault = res.groups.find(g => g.selected)
                    const initialGroupValue = matchedSaved?.value || serverDefault?.value || res.groups[0].value
                    setOpenConnectGroupPrompt({
                        profile: target,
                        groups: res.groups,
                        promptMessage: res.promptMessage,
                        initialGroupValue
                    })
                    return
                }

                if (res.success && Array.isArray(res.groups) && res.groups.length === 1) {
                    const only = res.groups[0]
                    const updated: VpnProfile = {
                        ...target,
                        openConnectGroup: only.value,
                        openConnectGroupLabel: only.label
                    }
                    updateProfile(updated)
                    await performConnect(updated, flowId)
                    return
                }

                if (!res.success && res.error) {
                    addLog({
                        profileId: target.id,
                        profileName: target.name,
                        level: 'warning',
                        message: `Could not fetch OpenConnect groups (${res.error}); continuing direct connection...`
                    })
                }
            } catch (error) {
                if (connectFlowIdRef.current !== flowId) return
                setIsFetchingOpenConnectGroups(false)
                addLog({
                    profileId: target.id,
                    profileName: target.name,
                    level: 'warning',
                    message: `Group probe skipped (${String(error)}); continuing direct connection...`
                })
            }
        }

        await performConnect(target, flowId)
    }, [addLog, performConnect, updateProfile])

    const confirmOpenConnectGroup = useCallback(async (group: OpenConnectAuthGroup) => {
        const prompt = openConnectGroupPrompt
        if (!prompt) return
        const flowId = connectFlowIdRef.current
        const updated: VpnProfile = {
            ...prompt.profile,
            openConnectGroup: group.value,
            openConnectGroupLabel: group.label
        }
        setOpenConnectGroupPrompt(null)
        updateProfile(updated)
        await performConnect(updated, flowId)
    }, [openConnectGroupPrompt, performConnect, updateProfile])

    const cancelOpenConnectGroup = useCallback(() => {
        connectFlowIdRef.current++
        pendingGroupFlowRef.current = false
        setIsFetchingOpenConnectGroups(false)
        setOpenConnectGroupPrompt(null)
        setConnectionState('disconnected')
    }, [])

    const disconnect = useCallback(async () => {
        connectFlowIdRef.current++
        pendingRouting.current = null
        applyingRouting.current = null
        failoverInProgressRef.current = false
        setFailoverProbing(false)
        setFailoverNotice(null)
        const wasWaitingForGroup = pendingGroupFlowRef.current
        pendingGroupFlowRef.current = false
        setIsFetchingOpenConnectGroups(false)
        setOpenConnectGroupPrompt(null)
        if (wasWaitingForGroup) {
            setConnectionState('disconnected')
            return
        }

        setConnectionState('disconnecting')

        if (currentProfile) {
            addLog({
                profileId: currentProfile.id,
                profileName: currentProfile.name,
                level: 'info',
                message: 'Disconnecting...'
            })
        }

        try {
            if (window.electronAPI) {
                await window.electronAPI.disconnect()
            } else {
                await new Promise(resolve => setTimeout(resolve, 250))
            }

            if (currentProfile) {
                addLog({
                    profileId: currentProfile.id,
                    profileName: currentProfile.name,
                    level: 'success',
                    message: 'Disconnected'
                })
            }
        } catch (error) {
            console.error('Disconnect error:', error)
        } finally {
            setConnectionState('disconnected')
            setStats({
                uploadSpeed: 0,
                downloadSpeed: 0,
                totalUploaded: 0,
                totalDownloaded: 0,
                connectedTime: 0,
                privateIp: '',
                publicIp: '',
                mtu: 1400
            })
        }
    }, [currentProfile, addLog])

    const updateSettings = useCallback(async (newSettings: Partial<AppSettings>): Promise<boolean> => {
        const previous = settingsRef.current
        const isModeLocked = connectionStateRef.current !== 'disconnected' && connectionStateRef.current !== 'error'
        const sanitizedSettings: Partial<AppSettings> = isModeLocked && 'connectionMode' in newSettings
            ? { ...newSettings, connectionMode: previous.connectionMode }
            : newSettings
        const changed = (Object.keys(sanitizedSettings) as (keyof AppSettings)[])
            .filter(key => JSON.stringify(previous[key]) !== JSON.stringify(sanitizedSettings[key]))
        // A blur followed by Save, window focus changes, or locked mode switches must not restart VPN.
        if (!changed.length) return isModeLocked && 'connectionMode' in newSettings && newSettings.connectionMode !== previous.connectionMode
            ? false
            : (applyingRouting.current || true)
        const merged = { ...previous, ...sanitizedSettings }
        settingsRef.current = merged
        setSettings(merged)
        // Register or remove the elevated Windows Task Scheduler logon task immediately.
        if (changed.includes('startWithWindows') && window.electronAPI?.setAutostart) {
            try {
                await window.electronAPI.setAutostart(merged.startWithWindows === true)
                addLog({
                    profileId: 'system',
                    profileName: 'System',
                    level: 'success',
                    message: merged.startWithWindows
                        ? 'Start with Windows enabled (elevated Task Scheduler logon task registered)'
                        : 'Start with Windows disabled (Windows startup task removed)'
                })
            } catch (err) {
                const reverted = { ...merged, startWithWindows: previous.startWithWindows }
                settingsRef.current = reverted
                setSettings(reverted)
                addLog({
                    profileId: 'system',
                    profileName: 'System',
                    level: 'error',
                    message: `Start with Windows failed: ${String(err)}`
                })
                return false
            }
        }
        // Toggling Minimize in System Tray only applies immediately in Rust window handler.
        if (changed.includes('minimizeToTrayOnly') && window.electronAPI?.setMinimizeToTrayOnly) {
            void window.electronAPI.setMinimizeToTrayOnly(merged.minimizeToTrayOnly === true)
        }
        // Toggling Smart Auto-Failover arms/disarms the health watchdog immediately without dropping VPN.
        if (changed.includes('autoFailover') && window.electronAPI?.setSmartFailover) {
            void window.electronAPI.setSmartFailover(merged.autoFailover === true)
        }
        const routingKeys: (keyof AppSettings)[] = ['bypassIranRoutes', 'bypassPrivateIps', 'blockAds', 'blockMalware', 'killSwitch', 'allowLan', 'lanProxyPort', 'splitTunnelMode', 'splitTunnelApps', 'tlsFragment', 'tlsFragmentPackets', 'tlsFragmentLength', 'tlsFragmentInterval', 'tlsFragmentFallbackDelay', 'tlsRecordFragment', 'chainProxyProfileId', 'bypassDomains', 'bypassIps', 'tunStack', 'mtuSize', 'forceXhttpStreamUp', 'vpnCore']
        if (!changed.some(key => routingKeys.includes(key)) || connectionStateRef.current !== 'connected' || !window.electronAPI) return true
        pendingRouting.current = merged
        if (applyingRouting.current) return applyingRouting.current
        const apply = (async () => {
            let succeeded = true
            while (pendingRouting.current) {
                const applyFlowId = connectFlowIdRef.current
                const snapshot = pendingRouting.current
                pendingRouting.current = null
                const active = currentProfileRef.current
                if (connectionStateRef.current !== 'connected' || !active) break
                const profile = withEffectiveXhttpMode(active, snapshot.forceXhttpStreamUp)
                const bypass = snapshot.bypassIranRoutes === true
                const singboxProtos = new Set(['vless', 'vmess', 'trojan', 'shadowsocks', 'hysteria2', 'tuic', 'anytls', 'wireguard'])
                const smartFailover = snapshot.autoFailover === true && singboxProtos.has(profile.protocol)
                const chainEntryProfile = snapshot.chainProxyProfileId
                    ? (() => {
                        const found = profilesRef.current.find(p =>
                            p.id === snapshot.chainProxyProfileId &&
                            p.id !== profile.id &&
                            singboxProtos.has(p.protocol)
                        )
                        return found ? withEffectiveXhttpMode(found, snapshot.forceXhttpStreamUp) : undefined
                    })()
                    : undefined
                const routing = {
                    bypassIranRoutes: bypass,
                    bypassPrivateIps: bypass,
                    blockAds: snapshot.blockAds === true,
                    blockMalware: snapshot.blockMalware === true,
                    killSwitch: snapshot.killSwitch === true,
                    allowLan: snapshot.allowLan === true,
                    lanProxyPort: snapshot.lanProxyPort || 10808,
                    splitTunnelMode: snapshot.splitTunnelMode || 'off',
                    splitTunnelApps: snapshot.splitTunnelApps || [],
                    smartFailover,
                    tlsFragment: snapshot.tlsFragment === true,
                    tlsFragmentPackets: snapshot.tlsFragmentPackets || 'tlshello',
                    tlsFragmentLength: snapshot.tlsFragmentLength || '10-50',
                    tlsFragmentInterval: snapshot.tlsFragmentInterval || '10-20',
                    tlsFragmentFallbackDelay: snapshot.tlsFragmentFallbackDelay || '500ms',
                    tlsRecordFragment: snapshot.tlsRecordFragment === true,
                    chainEntryProfile,
                    bypassDomains: snapshot.bypassDomains || [],
                    bypassIps: snapshot.bypassIps || []
                }
                const enriched = { ...profile, ...routing,
                    tunnelDnsUrl: snapshot.tunnelDnsUrl,
                    tunnelDnsFakeIp: snapshot.tunnelDnsFakeIp,
                    preferIpv6: snapshot.preferIpv6,
                    openConnectServerDns: snapshot.openConnectServerDns,
                    vpnCore: snapshot.vpnCore || 'auto',
                    connectionMode: snapshot.connectionMode || 'vpn',
                    singboxConfig: profile.singboxConfig ? { ...profile.singboxConfig, ...routing, mtu: snapshot.mtuSize, tunStack: snapshot.tunStack } : undefined }
                try {
                    addLog({
                        profileId: profile.id,
                        profileName: profile.name,
                        level: 'info',
                        message: 'Applying updated bypass rules...'
                    })
                    const result = await window.electronAPI!.connect(enriched)
                    if (connectFlowIdRef.current !== applyFlowId) break
                    if (!result.success) throw new Error(result.error || 'Could not apply routing settings')
                    addLog({
                        profileId: profile.id,
                        profileName: profile.name,
                        level: 'success',
                        message: 'Bypass settings applied to active connection'
                    })
                } catch (error) {
                    if (connectFlowIdRef.current !== applyFlowId) break
                    succeeded = false
                    pendingRouting.current = null
                    addLog({ profileId: profile.id, profileName: profile.name, level: 'error', message: `Settings saved; reconnect to apply them: ${String(error)}` })
                }
            }
            return succeeded
        })()
        applyingRouting.current = apply
        try { return await apply } finally { if (applyingRouting.current === apply) applyingRouting.current = null }
    }, [addLog])

    const dismissFailoverNotice = useCallback(() => {
        setFailoverNotice(null)
    }, [])

    const switchBackFromFailover = useCallback(async () => {
        const notice = failoverNotice
        if (!notice) return
        const original = profilesRef.current.find(p => p.id === notice.fromProfileId)
        setFailoverNotice(null)
        if (!original) return
        selectProfile(original)
        await connectRef.current(original)
    }, [failoverNotice, selectProfile])

    handleFailoverTriggeredRef.current = async (payload) => {
        const api = window.electronAPI
        if (!api?.probeFailoverCandidates || failoverInProgressRef.current) return
        if (connectionStateRef.current !== 'connected' || settingsRef.current.autoFailover !== true) return
        const failed = currentProfileRef.current
        if (!failed || (payload.profileId && failed.id !== payload.profileId)) return

        const singboxProtos = new Set(['vless', 'vmess', 'trojan', 'shadowsocks', 'hysteria2', 'tuic', 'anytls', 'wireguard'])
        const relayId = settingsRef.current.chainProxyProfileId || ''
        const force = settingsRef.current.forceXhttpStreamUp
        const vpnCore = settingsRef.current.vpnCore || 'auto'
        const sameSub = failed.subscriptionId
            ? profilesRef.current.filter(p =>
                p.id !== failed.id &&
                p.id !== relayId &&
                p.subscriptionId === failed.subscriptionId &&
                singboxProtos.has(p.protocol)
            )
            : []
        const pool = sameSub.length > 0
            ? sameSub
            : profilesRef.current.filter(p =>
                p.id !== failed.id &&
                p.id !== relayId &&
                singboxProtos.has(p.protocol)
            )
        const candidates = pool.slice(0, 12).map(p => ({ ...withEffectiveXhttpMode(p, force), vpnCore }))
        if (candidates.length === 0) {
            addLog({
                profileId: failed.id,
                profileName: failed.name,
                level: 'warning',
                message: `Smart Failover: "${failed.name}" timed out, but no backup servers are available.`
            })
            return
        }

        const flowId = connectFlowIdRef.current
        failoverInProgressRef.current = true
        setFailoverProbing(true)
        addLog({
            profileId: failed.id,
            profileName: failed.name,
            level: 'warning',
            message: `Smart Failover: "${failed.name}" timed out (~10s). Testing ${candidates.length} backup servers...`
        })

        try {
            const probe = await api.probeFailoverCandidates(candidates)
            if (connectFlowIdRef.current !== flowId || probe.cancelled) return
            const best = probe.bestProfileId
                ? profilesRef.current.find(p => p.id === probe.bestProfileId)
                : undefined
            if (best) {
                const nextFlowId = ++connectFlowIdRef.current
                setCurrentProfile(best)
                localStorage.setItem('vpn-selected-profile', best.id)
                addLog({
                    profileId: best.id,
                    profileName: best.name,
                    level: 'info',
                    message: `Smart Failover: Switching from "${failed.name}" to "${best.name}" (${probe.latency}ms)...`
                })
                await performConnect(best, nextFlowId)
                if (connectFlowIdRef.current === nextFlowId && connectionStateRef.current === 'connected') {
                    setFailoverNotice({
                        fromProfileId: failed.id,
                        fromProfileName: failed.name,
                        toProfileId: best.id,
                        toProfileName: best.name,
                        reason: payload.reason || 'Timed out (~10s)',
                        latencyMs: probe.latency > 0 ? probe.latency : undefined,
                        timestamp: Date.now()
                    })
                    addLog({
                        profileId: best.id,
                        profileName: best.name,
                        level: 'success',
                        message: `Smart Failover: Active server switched to "${best.name}" (${probe.latency}ms) after "${failed.name}" timed out`
                    })
                }
            } else {
                addLog({
                    profileId: failed.id,
                    profileName: failed.name,
                    level: 'warning',
                    message: `Smart Failover: No backup servers responded (local internet may be offline). Staying on "${failed.name}".`
                })
                if (probe.pausedTun && connectFlowIdRef.current === flowId) {
                    const restoreFlowId = ++connectFlowIdRef.current
                    await performConnect(failed, restoreFlowId)
                }
            }
        } catch (err) {
            if (connectFlowIdRef.current === flowId) {
                addLog({
                    profileId: failed.id,
                    profileName: failed.name,
                    level: 'warning',
                    message: `Smart Failover check failed: ${String(err)}`
                })
            }
        } finally {
            failoverInProgressRef.current = false
            setFailoverProbing(false)
        }
    }

    connectRef.current = connect
    disconnectRef.current = disconnect

    // Sync saved Start with Windows & Minimize in System Tray only preferences once on startup.
    const autostartSyncedRef = useRef(false)
    useEffect(() => {
        if (!loaded || autostartSyncedRef.current) return
        autostartSyncedRef.current = true
        if (window.electronAPI?.setMinimizeToTrayOnly) {
            void window.electronAPI.setMinimizeToTrayOnly(settings.minimizeToTrayOnly === true)
        }
        if (settings.startWithWindows === true && window.electronAPI?.setAutostart) {
            void window.electronAPI.setAutostart(true).then(() => {
                addLog({
                    profileId: 'system',
                    profileName: 'System',
                    level: 'info',
                    message: 'Verified Start with Windows logon task (elevated)'
                })
            }).catch((err) => {
                addLog({
                    profileId: 'system',
                    profileName: 'System',
                    level: 'warning',
                    message: `Could not verify Start with Windows task: ${String(err)}`
                })
            })
        }
    }, [loaded, settings.startWithWindows, addLog])

    // Resilient Auto-Connect on startup when enabled (retries briefly if Windows Wi-Fi/DHCP
    // is still initializing right after sign-in/reboot, and aborts immediately on user cancel).
    const autoConnectTriggeredRef = useRef(false)
    useEffect(() => {
        if (!loaded || autoConnectTriggeredRef.current) return
        if (settings.autoConnect === true && currentProfile && connectionState === 'disconnected') {
            autoConnectTriggeredRef.current = true
            const target = currentProfile
            let cancelled = false
            void (async () => {
                const retryDelaysMs = [4000, 7000, 10000]
                await connectRef.current(target)
                for (let i = 0; i < retryDelaysMs.length; i++) {
                    const lastFlow = connectFlowIdRef.current
                    if (cancelled || connectionStateRef.current === 'connected' || connectionStateRef.current === 'connecting') {
                        return
                    }
                    if (connectionStateRef.current !== 'error') {
                        return
                    }
                    addLog({
                        profileId: target.id,
                        profileName: target.name,
                        level: 'info',
                        message: `Startup auto-connect retry ${i + 1}/${retryDelaysMs.length} in ${retryDelaysMs[i] / 1000}s (waiting for network)...`
                    })
                    await new Promise(resolve => setTimeout(resolve, retryDelaysMs[i]))
                    if (cancelled || connectFlowIdRef.current !== lastFlow || connectionStateRef.current !== 'error') {
                        return
                    }
                    await connectRef.current(target)
                }
            })()
            return () => { cancelled = true }
        }
    }, [loaded, settings.autoConnect, currentProfile, connectionState, addLog])

    const startHotspot = useCallback(async (config: HotspotStartConfig): Promise<HotspotStatus> => {
        if (!window.electronAPI?.startHotspot) {
            throw new Error('Wi-Fi VPN Hotspot is only available in the Windows desktop app.')
        }
        const status = await window.electronAPI.startHotspot(config)
        setHotspotStatus(status)
        return status
    }, [])

    const stopHotspot = useCallback(async (): Promise<HotspotStatus> => {
        if (!window.electronAPI?.stopHotspot) {
            return DEFAULT_HOTSPOT_STATUS
        }
        const status = await window.electronAPI.stopHotspot()
        setHotspotStatus(status)
        return status
    }, [])

    const contextValue = useMemo(() => ({
        connectionState,
        currentProfile,
        stats,
        originalIp,
        failoverNotice,
        failoverProbing,
        switchBackFromFailover,
        dismissFailoverNotice,
        openConnectGroupPrompt,
        isFetchingOpenConnectGroups,
        confirmOpenConnectGroup,
        cancelOpenConnectGroup,
        profiles,
        addProfile,
        updateProfile,
        deleteProfile,
        selectProfile,
        subscriptions,
        addSubscription,
        updateSubscription,
        deleteSubscription,
        refreshSubscription,
        refreshingSubIds,
        connect,
        disconnect,
        testAllPings,
        testSingleProfile,
        clearPings,
        cancelPings,
        pingProgress,
        isTestingPings,
        testingProfileIds,
        logs,
        addLog,
        clearLogs,
        settings,
        updateSettings,
        hotspotStatus,
        startHotspot,
        stopHotspot
    }), [
        connectionState,
        currentProfile,
        stats,
        originalIp,
        failoverNotice,
        failoverProbing,
        switchBackFromFailover,
        dismissFailoverNotice,
        openConnectGroupPrompt,
        isFetchingOpenConnectGroups,
        confirmOpenConnectGroup,
        cancelOpenConnectGroup,
        profiles,
        addProfile,
        updateProfile,
        deleteProfile,
        selectProfile,
        subscriptions,
        addSubscription,
        updateSubscription,
        deleteSubscription,
        refreshSubscription,
        refreshingSubIds,
        connect,
        disconnect,
        testAllPings,
        testSingleProfile,
        clearPings,
        cancelPings,
        pingProgress,
        isTestingPings,
        testingProfileIds,
        logs,
        addLog,
        clearLogs,
        settings,
        updateSettings,
        hotspotStatus,
        startHotspot,
        stopHotspot
    ])

    return (
        <VpnContext.Provider value={contextValue}>
            {children}
        </VpnContext.Provider>
    )
}
