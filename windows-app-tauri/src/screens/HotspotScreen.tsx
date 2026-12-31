import { useCallback, useEffect, useId, useMemo, useRef, useState } from 'react'
import {
    Wifi,
    WifiOff,
    Eye,
    EyeOff,
    Copy,
    Check,
    RefreshCw,
    QrCode,
    Smartphone,
    AlertTriangle,
    CheckCircle2,
    XCircle,
    Shuffle,
    Power,
    Cable,
    Radio,
    FileText,
    Download,
    FolderOpen
} from 'lucide-react'
import { useVpn } from '../context/VpnContext'
import { generateHotspotPassword } from '../types'
import { encodeQrMatrix, encodeQrSvgPath } from '../utils/qrCode'
import type { HotspotAdapter, HotspotDiagStatus, HotspotPrerequisites, HotspotSharingMode } from '../types/electron'

function escapeWifiQrField(value: string): string {
    return value.replace(/([\\;,:"])/g, '\\$1')
}

function buildWifiQrPayload(ssid: string, password: string): string {
    return `WIFI:T:WPA;S:${escapeWifiQrField(ssid)};P:${escapeWifiQrField(password)};;`
}

function utf8ByteLength(str: string): number {
    return new TextEncoder().encode(str).length
}

function validateSsid(raw: string): string | null {
    const trimmed = raw.trim()
    if (!trimmed) return 'Enter a Wi-Fi name (1–32 characters).'
    if (utf8ByteLength(trimmed) > 32) return 'Wi-Fi name must be 32 bytes or fewer.'
    return null
}

function validatePassword(raw: string): string | null {
    if (raw.length < 8) return 'Password must be at least 8 characters (WPA2/WPA3 requirement).'
    if (utf8ByteLength(raw) > 63) return 'Password must be 63 bytes or fewer.'
    return null
}

function sharingModeMeta(mode: HotspotSharingMode | undefined, internetAdapter?: string | null) {
    switch (mode) {
        case 'lan-to-wifi':
            return {
                title: 'LAN → Wi-Fi VPN Hotspot',
                badge: 'ETHERNET + WI-FI',
                color: 'var(--accent-green)',
                bg: 'rgba(16, 185, 129, 0.12)',
                border: 'rgba(16, 185, 129, 0.35)',
                description: `Receiving internet from ${internetAdapter || 'Ethernet'} and broadcasting a dedicated unfiltered Wi-Fi hotspot at full speed.`
            }
        case 'wifi-repeater':
            return {
                title: 'Wi-Fi → Wi-Fi VPN Repeater (No LAN Cable)',
                badge: 'WI-FI ONLY REPEATER',
                color: '#60a5fa',
                bg: 'rgba(59, 130, 246, 0.12)',
                border: 'rgba(59, 130, 246, 0.38)',
                description: `Sharing internet received on ${internetAdapter || 'Wi-Fi'} directly over the same Wi-Fi adapter (Concurrent STA + SoftAP) with anti-loopback protection and automatic band/channel matching.`
            }
        case 'no-wifi':
            return {
                title: 'No Wi-Fi Adapter Detected',
                badge: 'WI-FI REQUIRED',
                color: 'var(--accent-red)',
                bg: 'rgba(239, 68, 68, 0.12)',
                border: 'rgba(239, 68, 68, 0.35)',
                description: 'Connect a built-in Wi-Fi card or USB Wi-Fi dongle to turn this PC into a VPN hotspot.'
            }
        default:
            return {
                title: 'Wi-Fi VPN Hotspot (Auto Mode)',
                badge: 'AUTO',
                color: 'var(--text-secondary)',
                bg: 'var(--bg-secondary)',
                border: 'var(--border-color)',
                description: 'Supports both Ethernet + Wi-Fi PCs and Wi-Fi-only laptops (Concurrent Wi-Fi Repeater). Band is automatically matched to your Wi-Fi hardware.'
            }
    }
}

export default function HotspotScreen() {
    const {
        settings,
        updateSettings,
        connectionState,
        currentProfile,
        stats,
        hotspotStatus,
        startHotspot,
        stopHotspot
    } = useVpn()

    const formHeadingId = useId()
    const ssidId = useId()
    const ssidHintId = useId()
    const ssidErrorId = useId()
    const passId = useId()
    const passHintId = useId()
    const passErrorId = useId()
    const adapterId = useId()
    const autoStartId = useId()
    const autoStartDescId = useId()
    const diagToggleId = useId()
    const diagDescId = useId()

    const ssidInputRef = useRef<HTMLInputElement>(null)
    const passInputRef = useRef<HTMLInputElement>(null)

    const [ssidDraft, setSsidDraft] = useState(settings.hotspotSsid || 'SecureVPN-Hotspot')
    const [passwordDraft, setPasswordDraft] = useState(settings.hotspotPassword || '')
    const [adapterDraft, setAdapterDraft] = useState(settings.hotspotAdapterId || '')

    const [ssidTouched, setSsidTouched] = useState(false)
    const [passTouched, setPassTouched] = useState(false)
    const [showPassword, setShowPassword] = useState(false)
    const [copiedPassword, setCopiedPassword] = useState(false)
    const [showQr, setShowQr] = useState(true)
    const [busy, setBusy] = useState(false)
    const [actionError, setActionError] = useState<string | null>(null)
    const [prereqs, setPrereqs] = useState<HotspotPrerequisites | null>(null)
    const [adapters, setAdapters] = useState<HotspotAdapter[]>([])
    const [checkingPrereqs, setCheckingPrereqs] = useState(false)
    const [diagStatus, setDiagStatus] = useState<HotspotDiagStatus | null>(null)
    const [diagBusy, setDiagBusy] = useState(false)
    const [exportBusy, setExportBusy] = useState(false)
    const [diagNotice, setDiagNotice] = useState<string | null>(null)

    useEffect(() => {
        if (settings.hotspotSsid && settings.hotspotSsid !== ssidDraft && !ssidTouched) {
            setSsidDraft(settings.hotspotSsid)
        }
    }, [settings.hotspotSsid])

    useEffect(() => {
        if (settings.hotspotPassword && !passwordDraft && !passTouched) {
            setPasswordDraft(settings.hotspotPassword)
        }
    }, [settings.hotspotPassword])

    useEffect(() => {
        setAdapterDraft(settings.hotspotAdapterId || '')
    }, [settings.hotspotAdapterId])

    const refreshDiagnostics = useCallback(async () => {
        const api = window.electronAPI
        if (!api?.checkHotspotPrerequisites) return
        setCheckingPrereqs(true)
        try {
            const report = await api.checkHotspotPrerequisites()
            setPrereqs(report)
            if (Array.isArray(report.wifiAdapters)) {
                setAdapters(report.wifiAdapters)
            }
        } catch {
            // Keep last known diagnostics
        } finally {
            setCheckingPrereqs(false)
        }
    }, [])

    useEffect(() => {
        void refreshDiagnostics()
    }, [refreshDiagnostics, connectionState, hotspotStatus.state])

    const refreshDiagLogStatus = useCallback(async () => {
        try {
            const st = await window.electronAPI?.getHotspotDiagnosticsStatus?.()
            if (st) setDiagStatus(st)
        } catch {
            // Ignore when unsupported
        }
    }, [])

    useEffect(() => {
        void refreshDiagLogStatus()
    }, [refreshDiagLogStatus, hotspotStatus.state, hotspotStatus.clients])

    const handleToggleDiagnostics = async (nextEnabled: boolean) => {
        setDiagBusy(true)
        setDiagNotice(null)
        try {
            await updateSettings({ hotspotDiagnostics: nextEnabled })
            const st = await window.electronAPI?.setHotspotDiagnosticsEnabled?.(nextEnabled)
            if (st) setDiagStatus(st)
            if (nextEnabled) {
                setDiagNotice('Diagnostic logging started. Reproduce the hotspot drop, then click "Export Hotspot Log".')
            } else {
                setDiagNotice('Diagnostic logging paused. You can still export the recorded log anytime.')
            }
        } catch (err) {
            setDiagNotice(`Could not toggle diagnostics: ${String(err instanceof Error ? err.message : err)}`)
        } finally {
            setDiagBusy(false)
        }
    }

    const handleExportDiagnostics = async () => {
        const api = window.electronAPI
        if (!api?.showSaveDialog || !api?.exportHotspotDiagnosticsLog) return
        setExportBusy(true)
        setDiagNotice(null)
        try {
            const stamp = new Date().toISOString().replace(/[:T]/g, '-').slice(0, 19)
            const chosen = await api.showSaveDialog({
                title: 'Export Hotspot Diagnostic Log',
                defaultPath: `SecureVPN-Hotspot-Diag-${stamp}.txt`,
                filters: [{ name: 'Diagnostic Log', extensions: ['txt', 'log'] }]
            })
            if (chosen.canceled || !chosen.filePath) {
                return
            }
            const res = await api.exportHotspotDiagnosticsLog(chosen.filePath)
            const kb = Math.max(1, Math.round(res.bytes / 1024))
            setDiagNotice(`Diagnostic report saved (${kb} KB) to: ${res.path}`)
            void refreshDiagLogStatus()
        } catch (err) {
            setDiagNotice(`Export failed: ${String(err instanceof Error ? err.message : err)}`)
        } finally {
            setExportBusy(false)
        }
    }

    const handleOpenLogsFolder = async () => {
        try {
            await window.electronAPI?.openHotspotDiagnosticsFolder?.()
        } catch {
            // Ignore
        }
    }

    const activeConnectionMode = connectionState === 'connected'
        ? (stats.connectionMode || (currentProfile?.protocol === 'openconnect' ? 'vpn' : settings.connectionMode || 'vpn'))
        : (settings.connectionMode || 'vpn')
    const isProxyMode = activeConnectionMode === 'proxy'
    const isVpnConnected = connectionState === 'connected' && !isProxyMode
    const isRunning = hotspotStatus.state === 'running'
    const isTransitioning = busy || hotspotStatus.state === 'starting' || hotspotStatus.state === 'stopping'

    const ssidError = ssidTouched ? validateSsid(ssidDraft) : null
    const passError = passTouched ? validatePassword(passwordDraft) : null

    const hasUnsavedActiveChanges = isRunning && (
        ssidDraft.trim() !== (hotspotStatus.ssid || '') ||
        passwordDraft !== (settings.hotspotPassword || '') ||
        adapterDraft !== (settings.hotspotAdapterId || '')
    )

    const persistConfig = useCallback(async () => {
        await updateSettings({
            hotspotSsid: ssidDraft.trim(),
            hotspotPassword: passwordDraft,
            hotspotBand: 'auto',
            hotspotAdapterId: adapterDraft
        })
    }, [updateSettings, ssidDraft, passwordDraft, adapterDraft])

    const handleStartOrApply = async (e?: React.FormEvent) => {
        if (e) e.preventDefault()
        setActionError(null)
        setSsidTouched(true)
        setPassTouched(true)

        const sErr = validateSsid(ssidDraft)
        const pErr = validatePassword(passwordDraft)
        if (sErr) {
            ssidInputRef.current?.focus()
            return
        }
        if (pErr) {
            passInputRef.current?.focus()
            return
        }
        if (!isVpnConnected) {
            setActionError(
                isProxyMode
                    ? 'Switch from Proxy mode to VPN mode and connect first — Wi-Fi Hotspot shares the VPN tunnel adapter.'
                    : 'Connect Secure VPN in VPN mode first so the hotspot shares an unfiltered tunnel.'
            )
            return
        }

        setBusy(true)
        try {
            await persistConfig()
            await startHotspot({
                ssid: ssidDraft.trim(),
                password: passwordDraft,
                band: 'auto',
                adapterId: adapterDraft || null
            })
            void refreshDiagnostics()
        } catch (err) {
            setActionError(String(err instanceof Error ? err.message : err))
        } finally {
            setBusy(false)
        }
    }

    const handleStop = async () => {
        setActionError(null)
        setBusy(true)
        try {
            await stopHotspot()
            void refreshDiagnostics()
        } catch (err) {
            setActionError(String(err instanceof Error ? err.message : err))
        } finally {
            setBusy(false)
        }
    }

    const handleCopyPassword = async () => {
        if (!passwordDraft) return
        try {
            await navigator.clipboard.writeText(passwordDraft)
            setCopiedPassword(true)
            setTimeout(() => setCopiedPassword(false), 1800)
        } catch {
            // Clipboard unavailable
        }
    }

    const handleGeneratePassword = () => {
        const next = generateHotspotPassword(10)
        setPasswordDraft(next)
        setPassTouched(false)
        setShowPassword(true)
        void updateSettings({ hotspotPassword: next })
    }

    const wifiQr = useMemo(() => {
        const activeSsid = (isRunning ? hotspotStatus.ssid : ssidDraft.trim()) || ''
        if (!activeSsid || passwordDraft.length < 8) return null
        try {
            const payload = buildWifiQrPayload(activeSsid, passwordDraft)
            const matrix = encodeQrMatrix(payload)
            return encodeQrSvgPath(matrix, 3)
        } catch {
            return null
        }
    }, [isRunning, hotspotStatus.ssid, ssidDraft, passwordDraft])

    const statusBadge = (() => {
        switch (hotspotStatus.state) {
            case 'running':
                return { label: 'ACTIVE', color: 'var(--accent-green)', bg: 'rgba(16, 185, 129, 0.16)', border: 'rgba(16, 185, 129, 0.42)' }
            case 'starting':
                return { label: 'STARTING…', color: '#f59e0b', bg: 'rgba(245, 158, 11, 0.16)', border: 'rgba(245, 158, 11, 0.4)' }
            case 'stopping':
                return { label: 'STOPPING…', color: '#f59e0b', bg: 'rgba(245, 158, 11, 0.16)', border: 'rgba(245, 158, 11, 0.4)' }
            case 'failed':
                return { label: 'ERROR', color: 'var(--accent-red)', bg: 'rgba(239, 68, 68, 0.15)', border: 'rgba(239, 68, 68, 0.4)' }
            default:
                return { label: 'OFF', color: 'var(--text-secondary)', bg: 'rgba(148, 163, 184, 0.12)', border: 'var(--border-color)' }
        }
    })()

    const currentSharingMode = isRunning
        ? (hotspotStatus.sharingMode || prereqs?.sharingMode)
        : prereqs?.sharingMode
    const currentInternetAdapter = isRunning
        ? (hotspotStatus.internetAdapter || prereqs?.internetAdapter)
        : prereqs?.internetAdapter
    const modeInfo = sharingModeMeta(currentSharingMode, currentInternetAdapter)
    const visibleError = actionError || (hotspotStatus.state === 'failed' ? hotspotStatus.message : null)
    const stoppedNotice = !visibleError && hotspotStatus.state === 'stopped' && hotspotStatus.message && hotspotStatus.message !== 'Stopped by user'
        ? hotspotStatus.message
        : null

    return (
        <div className="settings-screen" style={{ display: 'flex', flexDirection: 'column', gap: 'var(--spacing-md)' }}>
            {/* Top Page Header */}
            <div className="card-header" style={{ marginBottom: 0 }}>
                <div style={{ display: 'flex', alignItems: 'center', gap: '10px', flexWrap: 'wrap' }}>
                    {isRunning ? (
                        <Wifi size={22} style={{ color: 'var(--accent-green)' }} aria-hidden="true" />
                    ) : (
                        <WifiOff size={22} style={{ color: 'var(--text-secondary)' }} aria-hidden="true" />
                    )}
                    <h2 className="card-title" style={{ margin: 0 }}>Wi-Fi VPN Hotspot</h2>
                    <span
                        style={{
                            fontSize: '0.72rem',
                            fontWeight: 700,
                            letterSpacing: '0.04em',
                            padding: '3px 9px',
                            borderRadius: '999px',
                            color: statusBadge.color,
                            background: statusBadge.bg,
                            border: `1px solid ${statusBadge.border}`
                        }}
                    >
                        {statusBadge.label}
                    </span>
                </div>

                <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                    <button
                        type="button"
                        className="btn btn-secondary"
                        style={{ padding: '8px 11px', fontSize: '0.82rem' }}
                        onClick={() => void refreshDiagnostics()}
                        disabled={checkingPrereqs}
                        title="Refresh network & Wi-Fi readiness"
                    >
                        <RefreshCw size={15} className={checkingPrereqs ? 'spin-animation' : ''} aria-hidden="true" />
                    </button>

                    {isRunning ? (
                        <button
                            type="button"
                            className="btn"
                            style={{
                                background: 'rgba(239, 68, 68, 0.16)',
                                color: '#fca5a5',
                                border: '1px solid rgba(239, 68, 68, 0.45)',
                                padding: '9px 16px',
                                fontWeight: 600,
                                display: 'inline-flex',
                                alignItems: 'center',
                                gap: '7px'
                            }}
                            onClick={() => void handleStop()}
                            disabled={isTransitioning}
                        >
                            <Power size={15} aria-hidden="true" />
                            {hotspotStatus.state === 'stopping' ? 'Stopping…' : 'Stop Hotspot'}
                        </button>
                    ) : (
                        <button
                            type="button"
                            className="btn btn-primary"
                            style={{
                                padding: '9px 16px',
                                fontWeight: 600,
                                display: 'inline-flex',
                                alignItems: 'center',
                                gap: '7px'
                            }}
                            onClick={() => void handleStartOrApply()}
                            disabled={isTransitioning}
                        >
                            <Wifi size={15} aria-hidden="true" />
                            {hotspotStatus.state === 'starting' || busy ? 'Starting…' : 'Start VPN Hotspot'}
                        </button>
                    )}
                </div>
            </div>

            {/* Detected Network Sharing Mode Card (LAN->Wi-Fi vs Wi-Fi->Wi-Fi Repeater) */}
            <div
                style={{
                    background: modeInfo.bg,
                    border: `1px solid ${modeInfo.border}`,
                    borderRadius: '12px',
                    padding: '14px 16px',
                    display: 'flex',
                    alignItems: 'flex-start',
                    gap: '12px'
                }}
            >
                <div style={{ marginTop: '2px', color: modeInfo.color, flexShrink: 0 }} aria-hidden="true">
                    {currentSharingMode === 'lan-to-wifi' ? <Cable size={19} /> : <Radio size={19} />}
                </div>
                <div style={{ flex: 1 }}>
                    <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap' }}>
                        <strong style={{ fontSize: '0.9rem', color: 'var(--text-primary)' }}>{modeInfo.title}</strong>
                        <span
                            style={{
                                fontSize: '0.68rem',
                                fontWeight: 700,
                                padding: '2px 7px',
                                borderRadius: '999px',
                                color: modeInfo.color,
                                border: `1px solid ${modeInfo.border}`
                            }}
                        >
                            {modeInfo.badge}
                        </span>
                    </div>
                    <p style={{ margin: '4px 0 0', fontSize: '0.8rem', color: 'var(--text-secondary)', lineHeight: 1.45 }}>
                        {modeInfo.description}
                    </p>
                </div>
            </div>

            {/* Prerequisites Status Bar */}
            {prereqs && (
                <div
                    style={{
                        display: 'flex',
                        flexWrap: 'wrap',
                        gap: '10px',
                        padding: '11px 14px',
                        borderRadius: '10px',
                        background: 'var(--bg-card)',
                        border: '1px solid var(--border-color)',
                        fontSize: '0.78rem'
                    }}
                >
                    <span style={{ display: 'inline-flex', alignItems: 'center', gap: '5px', color: prereqs.hasWifiAdapter ? 'var(--accent-green)' : 'var(--accent-red)' }}>
                        {prereqs.hasWifiAdapter ? <CheckCircle2 size={14} aria-hidden="true" /> : <XCircle size={14} aria-hidden="true" />}
                        {prereqs.hasWifiAdapter
                            ? `Wi-Fi Ready (${prereqs.wifiAdapters[0]?.description || prereqs.wifiAdapters[0]?.name || 'Adapter'})`
                            : 'No Wi-Fi Adapter Found'}
                    </span>

                    <span style={{ color: 'var(--border-color)' }} aria-hidden="true">•</span>

                    <span style={{ display: 'inline-flex', alignItems: 'center', gap: '5px', color: prereqs.serviceAvailable ? 'var(--accent-green)' : 'var(--accent-red)' }}>
                        {prereqs.serviceAvailable ? <CheckCircle2 size={14} aria-hidden="true" /> : <XCircle size={14} aria-hidden="true" />}
                        {prereqs.serviceAvailable ? 'Windows Hotspot Service (icssvc)' : 'icssvc Service Disabled'}
                    </span>

                    <span style={{ color: 'var(--border-color)' }} aria-hidden="true">•</span>

                    <span style={{ display: 'inline-flex', alignItems: 'center', gap: '5px', color: isVpnConnected && prereqs.uplinkReady ? 'var(--accent-green)' : '#f59e0b' }}>
                        {isVpnConnected && prereqs.uplinkReady ? <CheckCircle2 size={14} aria-hidden="true" /> : <AlertTriangle size={14} aria-hidden="true" />}
                        {isProxyMode
                            ? 'Proxy Mode Active (Switch to VPN mode)'
                            : isVpnConnected && prereqs.uplinkAdapter
                                ? `VPN Tunnel Ready (${prereqs.uplinkAdapter})`
                                : 'Connect VPN (TUN mode) first'}
                    </span>
                </div>
            )}

            {/* Contextual Warnings */}
            {settings.splitTunnelMode === 'include' && (
                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', fontSize: '0.8rem', color: '#fbbf24', background: 'rgba(245, 158, 11, 0.1)', border: '1px solid rgba(245, 158, 11, 0.3)', borderRadius: '10px', padding: '10px 12px' }}>
                    <AlertTriangle size={16} style={{ flexShrink: 0 }} aria-hidden="true" />
                    <span>
                        Per-App Split Tunneling is set to <b>Include only</b> — devices connected to Wi-Fi Hotspot are not matched by local Windows app rules. Switch Split Tunneling to <b>Off</b> or <b>Exclude</b> in Settings so hotspot devices route through VPN.
                    </span>
                </div>
            )}

            {!isRunning && prereqs?.externalHotspotActive && (
                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', fontSize: '0.8rem', color: '#93c5fd', background: 'rgba(59, 130, 246, 0.1)', border: '1px solid rgba(59, 130, 246, 0.28)', borderRadius: '10px', padding: '10px 12px' }}>
                    <AlertTriangle size={16} style={{ flexShrink: 0 }} aria-hidden="true" />
                    <span>
                        Windows Mobile Hotspot is currently active outside Secure VPN. Clicking <b>Start VPN Hotspot</b> will restart it bound directly to your VPN tunnel.
                    </span>
                </div>
            )}

            {/* Live Error / Notice Announcement */}
            <div role="status" aria-live="polite" style={{ minHeight: (visibleError || stoppedNotice) ? 'auto' : 0 }}>
                {visibleError && (
                    <div
                        style={{
                            display: 'flex',
                            alignItems: 'flex-start',
                            gap: '8px',
                            padding: '10px 14px',
                            borderRadius: '10px',
                            background: 'rgba(239, 68, 68, 0.12)',
                            border: '1px solid rgba(239, 68, 68, 0.35)',
                            color: '#fca5a5',
                            fontSize: '0.82rem',
                            lineHeight: 1.45
                        }}
                    >
                        <XCircle size={16} style={{ flexShrink: 0, marginTop: '2px' }} aria-hidden="true" />
                        <span>{visibleError}</span>
                    </div>
                )}
                {stoppedNotice && (
                    <div
                        style={{
                            display: 'flex',
                            alignItems: 'flex-start',
                            gap: '8px',
                            padding: '10px 14px',
                            borderRadius: '10px',
                            background: 'rgba(245, 158, 11, 0.12)',
                            border: '1px solid rgba(245, 158, 11, 0.35)',
                            color: '#fcd34d',
                            fontSize: '0.82rem',
                            lineHeight: 1.45
                        }}
                    >
                        <AlertTriangle size={16} style={{ flexShrink: 0, marginTop: '2px' }} aria-hidden="true" />
                        <span>{stoppedNotice}</span>
                    </div>
                )}
            </div>

            {/* Active Broadcast Card + Offline Wi-Fi QR + Live Clients */}
            {isRunning && (
                <div
                    style={{
                        display: 'grid',
                        gridTemplateColumns: showQr && wifiQr ? '1fr auto' : '1fr',
                        gap: '16px',
                        padding: '16px',
                        borderRadius: '12px',
                        background: 'rgba(16, 185, 129, 0.08)',
                        border: '1px solid rgba(16, 185, 129, 0.35)'
                    }}
                >
                    <div style={{ display: 'flex', flexDirection: 'column', gap: '10px' }}>
                        <div style={{ display: 'flex', flexWrap: 'wrap', gap: '14px', fontSize: '0.84rem' }}>
                            <span><b>Wi-Fi:</b> <code style={{ fontFamily: 'monospace' }}>{hotspotStatus.ssid}</code></span>
                            <span><b>Uplink:</b> <code style={{ fontFamily: 'monospace' }}>{hotspotStatus.uplinkAdapter || 'VPN'}</code></span>
                            <span><b>Gateway:</b> <code style={{ fontFamily: 'monospace' }}>{hotspotStatus.gateway || '192.168.137.1'}</code></span>
                            <span><b>Band:</b> Auto</span>
                        </div>

                        <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: '8px', flexWrap: 'wrap' }}>
                            <span style={{ display: 'inline-flex', alignItems: 'center', gap: '6px', fontSize: '0.84rem', fontWeight: 600 }}>
                                <Smartphone size={15} aria-hidden="true" />
                                Connected Devices: {hotspotStatus.clients} / {hotspotStatus.maxClients || 8}
                            </span>
                            {wifiQr && (
                                <button
                                    type="button"
                                    className="btn btn-secondary"
                                    style={{ padding: '5px 10px', fontSize: '0.76rem', display: 'inline-flex', alignItems: 'center', gap: '5px' }}
                                    onClick={() => setShowQr(v => !v)}
                                    aria-expanded={showQr}
                                >
                                    <QrCode size={13} aria-hidden="true" />
                                    {showQr ? 'Hide Wi-Fi QR' : 'Show Wi-Fi QR'}
                                </button>
                            )}
                        </div>

                        {hotspotStatus.devices.length > 0 ? (
                            <div style={{ display: 'flex', flexWrap: 'wrap', gap: '6px' }}>
                                {hotspotStatus.devices.map((dev, idx) => (
                                    <span
                                        key={`${dev.mac}-${idx}`}
                                        style={{
                                            fontSize: '0.76rem',
                                            padding: '5px 10px',
                                            borderRadius: '999px',
                                            background: 'var(--bg-secondary)',
                                            border: '1px solid var(--border-color)',
                                            fontFamily: 'monospace'
                                        }}
                                    >
                                        {dev.hosts.length > 0 ? `${dev.hosts[0]} (${dev.mac})` : dev.mac}
                                    </span>
                                ))}
                            </div>
                        ) : (
                            <span style={{ fontSize: '0.8rem', color: 'var(--text-secondary)' }}>
                                Waiting for TV, phone, or console to join <b>{hotspotStatus.ssid}</b>…
                            </span>
                        )}
                    </div>

                    {showQr && wifiQr && (
                        <div style={{ display: 'flex', flexDirection: 'column', alignItems: 'center', gap: '5px' }}>
                            <div style={{ background: '#ffffff', padding: '10px', borderRadius: '10px' }}>
                                <svg
                                    viewBox={`0 0 ${wifiQr.viewBox} ${wifiQr.viewBox}`}
                                    width={118}
                                    height={118}
                                    role="img"
                                    aria-label={`Wi-Fi QR code for ${hotspotStatus.ssid}`}
                                    shapeRendering="crispEdges"
                                >
                                    <rect width={wifiQr.viewBox} height={wifiQr.viewBox} fill="#ffffff" />
                                    <path d={wifiQr.path} fill="#000000" />
                                </svg>
                            </div>
                            <span style={{ fontSize: '0.72rem', color: 'var(--text-secondary)' }}>Scan to join Wi-Fi</span>
                        </div>
                    )}
                </div>
            )}

            {/* Configuration Form Card */}
            <div
                style={{
                    background: 'var(--bg-card)',
                    border: '1px solid var(--border-color)',
                    borderRadius: '12px',
                    padding: '18px'
                }}
            >
                <h3 id={formHeadingId} style={{ margin: '0 0 14px', fontSize: '0.92rem', fontWeight: 600 }}>
                    Hotspot Configuration
                </h3>

                <form aria-labelledby={formHeadingId} onSubmit={handleStartOrApply} noValidate style={{ display: 'flex', flexDirection: 'column', gap: '14px' }}>
                    <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '14px' }}>
                        <div className="form-group" style={{ marginBottom: 0 }}>
                            <label className="form-label" htmlFor={ssidId}>
                                Hotspot Name (SSID) <span aria-hidden="true">*</span>
                            </label>
                            <span id={ssidHintId} style={{ display: 'block', fontSize: '0.73rem', color: 'var(--text-secondary)', marginBottom: '5px' }}>
                                1–32 characters
                            </span>
                            <input
                                ref={ssidInputRef}
                                id={ssidId}
                                name="hotspotSsid"
                                type="text"
                                className="form-input"
                                required
                                maxLength={32}
                                autoCorrect="off"
                                autoCapitalize="none"
                                spellCheck={false}
                                value={ssidDraft}
                                aria-invalid={ssidError ? 'true' : 'false'}
                                aria-describedby={ssidError ? `${ssidHintId} ${ssidErrorId}` : ssidHintId}
                                onChange={e => {
                                    setSsidDraft(e.target.value)
                                    if (ssidTouched && !validateSsid(e.target.value)) {
                                        setActionError(null)
                                    }
                                }}
                                onBlur={() => {
                                    setSsidTouched(true)
                                    if (!validateSsid(ssidDraft)) {
                                        void updateSettings({ hotspotSsid: ssidDraft.trim() })
                                    }
                                }}
                            />
                            {ssidError && (
                                <div id={ssidErrorId} style={{ color: '#fca5a5', fontSize: '0.75rem', marginTop: '4px' }}>
                                    Error: {ssidError}
                                </div>
                            )}
                        </div>

                        <div className="form-group" style={{ marginBottom: 0 }}>
                            <label className="form-label" htmlFor={passId}>
                                Wi-Fi Password <span aria-hidden="true">*</span>
                            </label>
                            <span id={passHintId} style={{ display: 'block', fontSize: '0.73rem', color: 'var(--text-secondary)', marginBottom: '5px' }}>
                                8–63 characters (WPA2/WPA3)
                            </span>
                            <div style={{ display: 'flex', gap: '6px' }}>
                                <input
                                    ref={passInputRef}
                                    id={passId}
                                    name="hotspotPassword"
                                    type={showPassword ? 'text' : 'password'}
                                    className="form-input"
                                    style={{ flex: 1, fontFamily: 'monospace' }}
                                    required
                                    minLength={8}
                                    maxLength={63}
                                    autoComplete="new-password"
                                    autoCorrect="off"
                                    autoCapitalize="none"
                                    spellCheck={false}
                                    value={passwordDraft}
                                    aria-invalid={passError ? 'true' : 'false'}
                                    aria-describedby={passError ? `${passHintId} ${passErrorId}` : passHintId}
                                    onChange={e => {
                                        setPasswordDraft(e.target.value)
                                        if (passTouched && !validatePassword(e.target.value)) {
                                            setActionError(null)
                                        }
                                    }}
                                    onBlur={() => {
                                        setPassTouched(true)
                                        if (!validatePassword(passwordDraft)) {
                                            void updateSettings({ hotspotPassword: passwordDraft })
                                        }
                                    }}
                                />
                                <button
                                    type="button"
                                    className="btn btn-secondary"
                                    style={{ padding: '0 10px' }}
                                    aria-pressed={showPassword}
                                    aria-label={showPassword ? 'Hide hotspot password' : 'Show hotspot password'}
                                    title={showPassword ? 'Hide password' : 'Show password'}
                                    onClick={() => setShowPassword(v => !v)}
                                >
                                    {showPassword ? <EyeOff size={15} aria-hidden="true" /> : <Eye size={15} aria-hidden="true" />}
                                </button>
                                <button
                                    type="button"
                                    className="btn btn-secondary"
                                    style={{ padding: '0 10px' }}
                                    aria-label="Copy hotspot password"
                                    title="Copy password"
                                    onClick={() => void handleCopyPassword()}
                                >
                                    {copiedPassword ? <Check size={15} aria-hidden="true" /> : <Copy size={15} aria-hidden="true" />}
                                </button>
                                <button
                                    type="button"
                                    className="btn btn-secondary"
                                    style={{ padding: '0 10px' }}
                                    aria-label="Generate random hotspot password"
                                    title="Generate strong password"
                                    onClick={handleGeneratePassword}
                                >
                                    <Shuffle size={15} aria-hidden="true" />
                                </button>
                            </div>
                            {passError && (
                                <div id={passErrorId} style={{ color: '#fca5a5', fontSize: '0.75rem', marginTop: '4px' }}>
                                    Error: {passError}
                                </div>
                            )}
                        </div>
                    </div>

                    <div className="form-group" style={{ marginBottom: 0 }}>
                        <label className="form-label" htmlFor={adapterId}>Wi-Fi Adapter</label>
                        <select
                            id={adapterId}
                            name="hotspotAdapterId"
                            className="form-input form-select"
                            value={adapterDraft}
                            onChange={e => {
                                setAdapterDraft(e.target.value)
                                void updateSettings({ hotspotAdapterId: e.target.value })
                            }}
                        >
                            <option value="">Auto (Recommended)</option>
                            {adapters.map(ad => (
                                <option key={ad.id} value={ad.id}>
                                    {ad.name} — {ad.description}
                                </option>
                            ))}
                        </select>
                    </div>

                    <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: '12px', paddingTop: '10px', borderTop: '1px solid var(--border-color)', flexWrap: 'wrap' }}>
                        <div style={{ flex: 1, minWidth: '220px' }}>
                            <label htmlFor={autoStartId} style={{ fontSize: '0.85rem', fontWeight: 500, display: 'block', cursor: 'pointer' }}>
                                Auto-start Hotspot when VPN connects
                            </label>
                            <span id={autoStartDescId} style={{ fontSize: '0.75rem', color: 'var(--text-secondary)' }}>
                                Automatically broadcasts this VPN hotspot on connect (and re-binds after Smart Failover). Always stops automatically when VPN disconnects, updates, or closes.
                            </span>
                        </div>
                        <div style={{ display: 'flex', alignItems: 'center', gap: '10px' }}>
                            {hasUnsavedActiveChanges && (
                                <button
                                    type="submit"
                                    className="btn btn-primary"
                                    style={{ padding: '7px 13px', fontSize: '0.8rem' }}
                                    disabled={isTransitioning}
                                >
                                    Apply &amp; Restart Hotspot
                                </button>
                            )}
                            <label className="toggle">
                                <input
                                    id={autoStartId}
                                    type="checkbox"
                                    role="switch"
                                    aria-describedby={autoStartDescId}
                                    checked={settings.hotspotAutoStart === true}
                                    onChange={e => {
                                        void updateSettings({
                                            hotspotAutoStart: e.target.checked,
                                            hotspotSsid: ssidDraft.trim() || 'SecureVPN-Hotspot',
                                            hotspotPassword: passwordDraft
                                        })
                                    }}
                                />
                                <span className="toggle-slider"></span>
                            </label>
                        </div>
                    </div>
                </form>
            </div>

            {/* Hotspot Diagnostics & Troubleshooting Log Card */}
            <div
                style={{
                    background: 'var(--bg-card)',
                    border: '1px solid var(--border-color)',
                    borderRadius: '12px',
                    padding: '16px 18px',
                    display: 'flex',
                    flexDirection: 'column',
                    gap: '12px'
                }}
            >
                <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: '12px', flexWrap: 'wrap' }}>
                    <div style={{ display: 'flex', alignItems: 'flex-start', gap: '10px', flex: 1, minWidth: '220px' }}>
                        <FileText size={18} style={{ color: (diagStatus?.enabled ?? settings.hotspotDiagnostics) ? '#60a5fa' : 'var(--text-secondary)', marginTop: '2px', flexShrink: 0 }} aria-hidden="true" />
                        <div>
                            <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap' }}>
                                <label htmlFor={diagToggleId} style={{ fontSize: '0.88rem', fontWeight: 600, cursor: 'pointer' }}>
                                    Hotspot Diagnostic Logging
                                </label>
                                {(diagStatus?.enabled ?? settings.hotspotDiagnostics) && (
                                    <span
                                        style={{
                                            fontSize: '0.68rem',
                                            fontWeight: 700,
                                            padding: '2px 7px',
                                            borderRadius: '999px',
                                            color: '#60a5fa',
                                            background: 'rgba(59, 130, 246, 0.14)',
                                            border: '1px solid rgba(59, 130, 246, 0.35)'
                                        }}
                                    >
                                        RECORDING{diagStatus ? ` • ${diagStatus.entryCount} events` : ''}
                                    </span>
                                )}
                            </div>
                            <span id={diagDescId} style={{ display: 'block', fontSize: '0.75rem', color: 'var(--text-secondary)', marginTop: '3px', lineHeight: 1.45 }}>
                                Records Wi-Fi channel/BSSID roaming, SoftAP state, icssvc, NCSI, ARP, routing, and Windows WLAN-AutoConfig reason codes so drops on corporate Wi-Fi can be diagnosed precisely. Passwords are automatically redacted.
                            </span>
                        </div>
                    </div>

                    <label className="toggle">
                        <input
                            id={diagToggleId}
                            type="checkbox"
                            role="switch"
                            aria-describedby={diagDescId}
                            disabled={diagBusy}
                            checked={diagStatus ? diagStatus.enabled : settings.hotspotDiagnostics === true}
                            onChange={e => void handleToggleDiagnostics(e.target.checked)}
                        />
                        <span className="toggle-slider"></span>
                    </label>
                </div>

                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap' }}>
                    <button
                        type="button"
                        className="btn btn-primary"
                        style={{ padding: '7px 14px', fontSize: '0.8rem', display: 'inline-flex', alignItems: 'center', gap: '6px' }}
                        disabled={exportBusy}
                        onClick={() => void handleExportDiagnostics()}
                    >
                        <Download size={14} aria-hidden="true" />
                        {exportBusy ? 'Collecting Windows WLAN & Hotspot Logs…' : 'Export Hotspot Log (.txt)'}
                    </button>

                    <button
                        type="button"
                        className="btn btn-secondary"
                        style={{ padding: '7px 12px', fontSize: '0.8rem', display: 'inline-flex', alignItems: 'center', gap: '6px' }}
                        onClick={() => void handleOpenLogsFolder()}
                    >
                        <FolderOpen size={14} aria-hidden="true" />
                        Open Logs Folder
                    </button>
                </div>

                {diagStatus?.logPath && (
                    <div style={{ fontSize: '0.73rem', color: 'var(--text-secondary)', fontFamily: 'monospace', wordBreak: 'break-all' }}>
                        Active file: {diagStatus.logPath}
                    </div>
                )}

                {diagNotice && (
                    <div
                        role="status"
                        aria-live="polite"
                        style={{
                            fontSize: '0.78rem',
                            color: '#93c5fd',
                            background: 'rgba(59, 130, 246, 0.1)',
                            border: '1px solid rgba(59, 130, 246, 0.28)',
                            borderRadius: '8px',
                            padding: '8px 11px',
                            wordBreak: 'break-word'
                        }}
                    >
                        {diagNotice}
                    </div>
                )}
            </div>
        </div>
    )
}
