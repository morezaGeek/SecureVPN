import { useVpn } from '../context/VpnContext'
import { Power, ArrowUp, ArrowDown, Clock, Globe, Shield, MapPin, Zap, Cpu, Activity, HardDrive, ChevronRight, RefreshCw, RotateCcw, X, Wifi } from 'lucide-react'
import { formatBytes, formatBits, formatDuration } from '../types'
import { getFlag } from '../components/Flags'
import { detectCountryCode, getCountryName, stripFlagEmojis } from '../utils/flags'
import { useEffect, useState, useRef, useCallback, type CSSProperties, type PointerEvent as ReactPointerEvent } from 'react'
import { orderProfilesBySubscription } from '../utils/profilePresentation'
import ProfilePicker from '../components/ProfilePicker'
import SubscriptionBadge from '../components/SubscriptionBadge'
import ConnectionModeSwitcher from '../components/ConnectionModeSwitcher'

type LatencyTestMode = 'manual' | '1s' | '5s' | '30s' | '60s'

const LATENCY_MODE_STORAGE_KEY = 'vpn-latency-mode'

function readInitialLatencyMode(): LatencyTestMode {
    const saved = localStorage.getItem(LATENCY_MODE_STORAGE_KEY)
    if (saved === 'manual' || saved === '1s' || saved === '5s' || saved === '30s' || saved === '60s') {
        return saved
    }
    return '5s'
}

const SLIDER_MAX_TRAVEL = 82

const CONNECTED_SPARKLES: Array<{ top: string; left: string; size: number; tail: number; duration: string; delay: string }> = [
    { top: '20%', left: '52%', size: 3.5, tail: 20, duration: '2.4s', delay: '-0.2s' },
    { top: '34%', left: '64%', size: 2.5, tail: 14, duration: '3.1s', delay: '-1.5s' },
    { top: '48%', left: '44%', size: 4,   tail: 24, duration: '2.1s', delay: '-0.8s' },
    { top: '56%', left: '60%', size: 3,   tail: 18, duration: '2.8s', delay: '-2.0s' },
    { top: '70%', left: '48%', size: 3,   tail: 19, duration: '2.5s', delay: '-1.1s' },
    { top: '26%', left: '34%', size: 2.5, tail: 15, duration: '3.3s', delay: '-2.6s' },
    { top: '63%', left: '30%', size: 2.5, tail: 16, duration: '2.9s', delay: '-0.5s' },
]

export default function HomeScreen() {
    const { connectionState, currentProfile, stats, originalIp, failoverNotice, failoverProbing, switchBackFromFailover, dismissFailoverNotice, profiles, subscriptions, settings, selectProfile, connect, disconnect, isFetchingOpenConnectGroups, hotspotStatus, stopHotspot } = useVpn()
    const orderedProfiles = orderProfilesBySubscription(profiles, subscriptions)
    const [latency, setLatency] = useState<number | null>(null)
    const [isTestingLatency, setIsTestingLatency] = useState(false)
    const [latencyTestMode, setLatencyTestMode] = useState<LatencyTestMode>(readInitialLatencyMode)
    const latencyIntervalRef = useRef<ReturnType<typeof setInterval> | null>(null)

    const handleLatencyModeChange = (mode: LatencyTestMode) => {
        setLatencyTestMode(mode)
        localStorage.setItem(LATENCY_MODE_STORAGE_KEY, mode)
    }
    const [dragOffset, setDragOffset] = useState<number | null>(null)
    const dragStateRef = useRef<{ pointerId: number; startX: number; baseOffset: number; moved: boolean } | null>(null)
    const suppressClickRef = useRef(false)

    // Check if current profile supports live tunnel latency measurement
    const isV2rayProtocol = currentProfile?.protocol &&
        ['vless', 'vmess', 'trojan', 'shadowsocks', 'hysteria2', 'tuic', 'anytls', 'wireguard', 'ikev2'].includes(currentProfile.protocol)

    // The service owns session time; switching tabs must not create a new clock.
    const elapsedTime = connectionState === 'connected' ? stats.connectedTime : 0

    const latencySession = useRef(0)
    const latencyBusy = useRef(false)
    useEffect(() => {
        latencySession.current++
        latencyBusy.current = false
        setLatency(null)
        setIsTestingLatency(false)
    }, [connectionState, currentProfile?.id])

    // Test latency function
    const testLatency = useCallback(async () => {
        const api = window.electronAPI
        if (!api || connectionState !== 'connected' || !isV2rayProtocol || latencyBusy.current) return
        const session = latencySession.current
        latencyBusy.current = true

        setIsTestingLatency(true)
        try {
            const latencyResult = await api.testLatency()

            if (latencySession.current !== session) return
            if (latencyResult.success && latencyResult.latency > 0) {
                setLatency(latencyResult.latency)
            } else {
                setLatency(-1)
            }
        } catch {
            if (latencySession.current === session) setLatency(-1)
        } finally {
            if (latencySession.current === session) {
                latencyBusy.current = false
                setIsTestingLatency(false)
            }
        }
    }, [connectionState, isV2rayProtocol, currentProfile?.id])

    useEffect(() => {
        if (connectionState === 'connected' && isV2rayProtocol) void testLatency()
    }, [connectionState, currentProfile?.id, isV2rayProtocol, testLatency])

    // Handle latency test mode changes
    useEffect(() => {
        // Clear any existing interval
        if (latencyIntervalRef.current) {
            clearInterval(latencyIntervalRef.current)
            latencyIntervalRef.current = null
        }

        // Reset latency when disconnected (keep user's selected polling interval, default 5s)
        if (connectionState !== 'connected') {
            setLatency(null)
            return
        }

        // Set up auto-test based on mode
        if (latencyTestMode !== 'manual' && isV2rayProtocol) {
            const intervals: Record<string, number> = {
                '1s': 1000,
                '5s': 5000,
                '30s': 30000,
                '60s': 60000
            }
            const interval = intervals[latencyTestMode]
            if (interval) {
                // Run immediately first
                testLatency()
                // Then set up interval
                latencyIntervalRef.current = setInterval(testLatency, interval)
            }
        }

        return () => {
            if (latencyIntervalRef.current) {
                clearInterval(latencyIntervalRef.current)
                latencyIntervalRef.current = null
            }
        }
    }, [latencyTestMode, connectionState, isV2rayProtocol, testLatency])

    const isSwitchDisabled = (!currentProfile && connectionState === 'disconnected') || connectionState === 'disconnecting'
    const isActiveOrConnecting = connectionState === 'connected' || connectionState === 'connecting'

    const handleToggleConnection = async () => {
        if (suppressClickRef.current) {
            suppressClickRef.current = false
            return
        }
        if (connectionState === 'disconnecting') return
        if (connectionState === 'connected' || connectionState === 'connecting') {
            await disconnect()
        } else {
            await connect()
        }
    }

    const handleSliderPointerDown = (event: ReactPointerEvent<HTMLButtonElement>) => {
        if (isSwitchDisabled || !event.isPrimary || event.button !== 0) return
        const baseOffset = connectionState === 'connected'
            ? SLIDER_MAX_TRAVEL
            : connectionState === 'connecting'
                ? Math.round(SLIDER_MAX_TRAVEL * 0.65)
                : 0
        dragStateRef.current = {
            pointerId: event.pointerId,
            startX: event.clientX,
            baseOffset,
            moved: false,
        }
        event.currentTarget.setPointerCapture?.(event.pointerId)
    }

    const handleSliderPointerMove = (event: ReactPointerEvent<HTMLButtonElement>) => {
        const drag = dragStateRef.current
        if (!drag || drag.pointerId !== event.pointerId) return
        const deltaX = event.clientX - drag.startX
        if (!drag.moved && Math.abs(deltaX) > 6) {
            drag.moved = true
        }
        if (drag.moved) {
            const clamped = Math.max(0, Math.min(SLIDER_MAX_TRAVEL, drag.baseOffset + deltaX))
            setDragOffset(clamped)
        }
    }

    const finishSliderDrag = (event: ReactPointerEvent<HTMLButtonElement>, commit: boolean) => {
        const drag = dragStateRef.current
        if (!drag || drag.pointerId !== event.pointerId) return
        dragStateRef.current = null
        event.currentTarget.releasePointerCapture?.(event.pointerId)
        if (!drag.moved) {
            setDragOffset(null)
            return
        }
        suppressClickRef.current = true
        const finalOffset = Math.max(0, Math.min(SLIDER_MAX_TRAVEL, drag.baseOffset + (event.clientX - drag.startX)))
        setDragOffset(null)
        if (!commit) return
        if (!isActiveOrConnecting && finalOffset >= SLIDER_MAX_TRAVEL * 0.42) {
            void connect()
        } else if (isActiveOrConnecting && finalOffset <= SLIDER_MAX_TRAVEL * 0.58) {
            void disconnect()
        }
    }

    const getButtonClass = () => {
        const dragCls = dragOffset !== null ? ' dragging' : ''
        switch (connectionState) {
            case 'connecting':
            case 'disconnecting':
                return `connection-button connect-slider connecting${dragCls}`
            case 'connected':
                return `connection-button connect-slider connected${dragCls}`
            default:
                return `connection-button connect-slider${dragCls}`
        }
    }

    const getStatusText = () => {
        if (isFetchingOpenConnectGroups) return 'Loading Groups...'
        switch (connectionState) {
            case 'connecting': return 'Connecting...'
            case 'connected': return 'Connected'
            case 'disconnecting': return 'Disconnecting...'
            case 'error': return 'Error'
            default: return 'Disconnected'
        }
    }

    const getPingDisplay = (value: number | null) => {
        if (isTestingLatency && (value === null || value < 0)) return '...'
        if (value === null) return '—'
        if (value < 0) return 'Error'
        return `${value}ms`
    }

    const getPingColor = (value: number | null) => {
        if (value === null || value < 0) return undefined
        if (value < 100) return 'var(--ping-good)'
        if (value < 300) return 'var(--ping-medium)'
        return 'var(--ping-bad)'
    }

    const totalDownloaded = Math.max(0, stats.totalDownloaded || 0)
    const totalUploaded = Math.max(0, stats.totalUploaded || 0)
    const totalTraffic = totalDownloaded + totalUploaded
    const detailEndpoint = connectionState === 'connected'
        ? (stats.publicIp || stats.privateIp)
        : currentProfile?.serverAddress
    const currentProfileCc = currentProfile
        ? detectCountryCode(currentProfile.name, currentProfile.countryCode, currentProfile.serverAddress)
        : ''
    const currentProfileDisplayName = currentProfile
        ? (currentProfileCc ? stripFlagEmojis(currentProfile.name) : currentProfile.name)
        : ''
    const resolvedLocationCode = stats.countryCode || currentProfileCc
    const resolvedLocationName = stats.countryName || (resolvedLocationCode ? getCountryName(resolvedLocationCode) : 'Location')
    const activeConnectionMode = connectionState === 'connected'
        ? (stats.connectionMode || (currentProfile?.protocol === 'openconnect' ? 'vpn' : settings.connectionMode || 'vpn'))
        : (settings.connectionMode || 'vpn')
    const sliderStyle = dragOffset !== null
        ? ({ '--slider-x': `${dragOffset}px` } as CSSProperties)
        : undefined

    return (
        <div className="home-screen">
            {/* Profile Selector - Shown when disconnected or error */}
            {profiles.length > 0 && (connectionState === 'disconnected' || connectionState === 'error') && (
                <div className="profile-selector-container">
                    <ProfilePicker profiles={orderedProfiles} subscriptions={subscriptions}
                        currentProfile={currentProfile} onSelect={selectProfile} />
                </div>
            )}

            {/* Connection Slider Toggle Area */}
            <div className="connection-button-container">
                <ConnectionModeSwitcher />
                <button
                    type="button"
                    className={getButtonClass()}
                    style={sliderStyle}
                    onClick={handleToggleConnection}
                    onPointerDown={handleSliderPointerDown}
                    onPointerMove={handleSliderPointerMove}
                    onPointerUp={e => finishSliderDrag(e, true)}
                    onPointerCancel={e => finishSliderDrag(e, false)}
                    disabled={isSwitchDisabled}
                    aria-pressed={isActiveOrConnecting}
                    aria-label={connectionState === 'connected' ? 'Disconnect VPN' : connectionState === 'connecting' ? 'Cancel VPN connection' : 'Connect VPN'}
                    title={!currentProfile ? 'Select a profile first' : (connectionState === 'connected' ? 'Slide left or click to disconnect' : 'Slide right or click to connect')}
                >
                    <span className="connect-slider-track" aria-hidden="true">
                        <span className="connect-slider-glow" />
                        {connectionState !== 'connected' && (
                            <span className="connect-slider-chevrons">
                                <ChevronRight size={16} strokeWidth={2.2} />
                                <ChevronRight size={16} strokeWidth={2.2} />
                            </span>
                        )}
                        {connectionState === 'connected' && (
                            <span className="connect-sparkles">
                                {CONNECTED_SPARKLES.map((spark, index) => (
                                    <span
                                        key={index}
                                        className="connect-sparkle"
                                        style={{
                                            top: spark.top,
                                            left: spark.left,
                                            '--spark-size': `${spark.size}px`,
                                            '--spark-tail': `${spark.tail}px`,
                                            '--spark-duration': spark.duration,
                                            '--spark-delay': spark.delay,
                                        } as CSSProperties}
                                    />
                                ))}
                            </span>
                        )}
                        <span className="connect-slider-thumb">
                            <Power className="connect-slider-power" strokeWidth={2} aria-hidden="true" />
                        </span>
                    </span>
                </button>

                <div className="connection-status">
                    <div className={`connection-status-badge ${connectionState}`}>
                        <span className="status-dot"></span>
                        <span className={`connection-status-text ${connectionState}`}>
                            {getStatusText().toUpperCase()}
                        </span>
                    </div>
                    {currentProfile && (
                        <p className="connection-status-detail">
                            {currentProfileCc && (
                                <span className="connection-detail-flag" aria-hidden="true">
                                    {getFlag(currentProfileCc, 20)}
                                </span>
                            )}
                            <span>{currentProfileDisplayName}</span>
                            {currentProfile.protocol === 'openconnect' && (currentProfile.openConnectGroupLabel || currentProfile.openConnectGroup)
                                ? ` • ${currentProfile.openConnectGroupLabel || currentProfile.openConnectGroup}`
                                : ''}
                            {detailEndpoint ? ` • ${detailEndpoint}` : ''}
                            {' '}<SubscriptionBadge profile={currentProfile} subscriptions={subscriptions} />
                        </p>
                    )}
                    {failoverProbing && (
                        <div className="failover-banner failover-probing" role="status">
                            <RefreshCw size={14} className="spin-icon" aria-hidden="true" />
                            <span>Server timed out — checking backup servers…</span>
                        </div>
                    )}
                    {!failoverProbing && failoverNotice && connectionState === 'connected' && (
                        <div className="failover-banner" role="status">
                            <div className="failover-banner-text">
                                <Zap size={14} aria-hidden="true" />
                                <span>
                                    <strong>Smart Failover:</strong>{' '}
                                    {stripFlagEmojis(failoverNotice.fromProfileName)} → {stripFlagEmojis(failoverNotice.toProfileName)}
                                    {failoverNotice.latencyMs ? ` (${failoverNotice.latencyMs}ms)` : ''}
                                </span>
                            </div>
                            <div className="failover-banner-actions">
                                <button
                                    type="button"
                                    className="failover-banner-btn"
                                    onClick={() => { void switchBackFromFailover() }}
                                    title={`Switch back to ${failoverNotice.fromProfileName}`}
                                >
                                    <RotateCcw size={12} aria-hidden="true" />
                                    <span>Switch back</span>
                                </button>
                                <button
                                    type="button"
                                    className="failover-banner-dismiss"
                                    onClick={dismissFailoverNotice}
                                    aria-label="Dismiss failover notice"
                                    title="Dismiss"
                                >
                                    <X size={13} aria-hidden="true" />
                                </button>
                            </div>
                        </div>
                    )}
                    {(hotspotStatus.state === 'running' || hotspotStatus.state === 'starting') && (
                        <div
                            className="failover-banner"
                            role="status"
                            style={{
                                borderColor: 'rgba(16, 185, 129, 0.4)',
                                background: 'rgba(16, 185, 129, 0.12)'
                            }}
                        >
                            <div className="failover-banner-text">
                                <Wifi size={14} style={{ color: 'var(--accent-green)' }} aria-hidden="true" />
                                <span>
                                    <strong>Wi-Fi VPN Hotspot:</strong>{' '}
                                    {hotspotStatus.state === 'starting'
                                        ? 'Starting…'
                                        : `${hotspotStatus.ssid} · ${hotspotStatus.clients}/${hotspotStatus.maxClients || 8} devices`}
                                </span>
                            </div>
                            {hotspotStatus.state === 'running' && (
                                <div className="failover-banner-actions">
                                    <button
                                        type="button"
                                        className="failover-banner-btn"
                                        onClick={() => { void stopHotspot() }}
                                        title="Stop Wi-Fi VPN Hotspot"
                                    >
                                        <Power size={12} aria-hidden="true" />
                                        <span>Stop</span>
                                    </button>
                                </div>
                            )}
                        </div>
                    )}
                </div>
            </div>

            {/* Prominent Session Data Usage Hero Card */}
            {(connectionState === 'connected' || connectionState === 'connecting') && (
                <section className="usage-highlight-card" aria-label="Session data usage">
                    <div className="usage-card-header">
                        <span className="usage-card-title">
                            <Activity size={14} aria-hidden="true" />
                            <span>Session Data Usage</span>
                        </span>
                        <span className="usage-card-pill">
                            {connectionState === 'connected' ? 'Live' : 'Starting'}
                        </span>
                    </div>

                    <div className="usage-metrics-grid">
                        <div className="usage-metric usage-metric-total">
                            <div className="usage-metric-label">
                                <span className="usage-icon-badge total" aria-hidden="true">
                                    <HardDrive size={12} />
                                </span>
                                <span>Total</span>
                            </div>
                            <div className="usage-metric-value total">
                                {formatBytes(totalTraffic)}
                            </div>
                        </div>

                        <div className="usage-metric usage-metric-down">
                            <div className="usage-metric-label">
                                <span className="usage-icon-badge down" aria-hidden="true">
                                    <ArrowDown size={12} />
                                </span>
                                <span>Downloaded</span>
                            </div>
                            <div className="usage-metric-value down">
                                {formatBytes(totalDownloaded)}
                            </div>
                        </div>

                        <div className="usage-metric usage-metric-up">
                            <div className="usage-metric-label">
                                <span className="usage-icon-badge up" aria-hidden="true">
                                    <ArrowUp size={12} />
                                </span>
                                <span>Uploaded</span>
                            </div>
                            <div className="usage-metric-value up">
                                {formatBytes(totalUploaded)}
                            </div>
                        </div>
                    </div>
                </section>
            )}

            {/* Integrated Stats Grid - Shown when connected or connecting */}
            {(connectionState === 'connected' || connectionState === 'connecting') && (
                <div className="stats-grid-compact">
                    <div className="stat-card stat-card-compact">
                        <ArrowDown size={12} className="stat-icon stat-icon-compact" />
                        <div className="stat-value-compact">{formatBits(stats.downloadSpeed)}/s</div>
                        <div className="stat-label-compact">Down</div>
                    </div>
                    <div className="stat-card stat-card-compact">
                        <ArrowUp size={12} className="stat-icon stat-icon-compact" />
                        <div className="stat-value-compact">{formatBits(stats.uploadSpeed)}/s</div>
                        <div className="stat-label-compact">Up</div>
                    </div>
                    <div className="stat-card stat-card-compact">
                        <Clock size={12} className="stat-icon stat-icon-compact" />
                        <div className="stat-value-compact">{formatDuration(elapsedTime)}</div>
                        <div className="stat-label-compact">Time</div>
                    </div>
                    <div className="stat-card stat-card-compact">
                        <Globe size={12} className="stat-icon stat-icon-compact" />
                        <div className="stat-value-xs">{stats.publicIp || stats.privateIp || '—'}</div>
                        <div className="stat-label-compact">
                            {stats.publicIp ? 'Public IP' : (activeConnectionMode === 'proxy' ? 'Local Proxy' : 'VPN IP')}
                        </div>
                    </div>
                    <div className="stat-card stat-card-compact">
                        <MapPin size={12} className="stat-icon stat-icon-compact" />
                        <div className="location-flag-wrapper">{getFlag(resolvedLocationCode, 34)}</div>
                        <div className="stat-label-compact">{resolvedLocationName}</div>
                    </div>
                    <div 
                        className="stat-card stat-card-compact clickable" 
                        onClick={testLatency}
                        style={{ cursor: isV2rayProtocol ? 'pointer' : 'default' }}
                        title={isV2rayProtocol ? "Click to test latency manually" : "Latency test not available for this protocol"}
                    >
                        <Zap size={12} className="stat-icon stat-icon-compact" color={getPingColor(latency)} />
                        <div className="stat-value-xs" style={{ color: getPingColor(latency) }}>
                            {getPingDisplay(latency)}
                        </div>
                        <div className="stat-label-compact">Live Ping</div>
                    </div>
                    <div className="stat-card stat-card-compact session-meta-row">
                        <span className="session-meta-item">
                            <Shield size={14} className="stat-icon stat-icon-compact" style={{ marginBottom: 0 }} aria-hidden="true" />
                            <span className="stat-label-compact" style={{ fontSize: '11px', marginTop: 0 }}>Original IP:</span>
                            <span className="stat-value-xs" style={{ fontSize: '12px' }}>{originalIp || '—'}</span>
                        </span>
                        {activeConnectionMode === 'proxy' && (
                            <span className="session-meta-item session-meta-divider">
                                <Globe size={13} className="stat-icon stat-icon-compact" style={{ marginBottom: 0 }} aria-hidden="true" />
                                <span className="stat-label-compact" style={{ fontSize: '11px', marginTop: 0 }}>System Proxy:</span>
                                <span className="stat-value-xs" style={{ fontSize: '12px' }}>{stats.privateIp || '127.0.0.1:2080'}</span>
                            </span>
                        )}
                        {stats.activeCore && (
                            <span className="session-meta-item session-meta-divider">
                                <Cpu size={13} className="stat-icon stat-icon-compact" style={{ marginBottom: 0 }} aria-hidden="true" />
                                <span className="stat-label-compact" style={{ fontSize: '11px', marginTop: 0 }}>Core:</span>
                                <span className="stat-value-xs" style={{ fontSize: '12px' }}>{stats.activeCore}</span>
                            </span>
                        )}
                    </div>
                </div>
            )}

            {/* Latency Test - Only for V2ray protocols when connected */}
            {connectionState === 'connected' && isV2rayProtocol && (
                <div className="latency-test-container">
                    <div className="latency-display">
                        <Zap size={14} style={{ color: getPingColor(latency) }} />
                        <span className="latency-value" style={{ color: getPingColor(latency) }}>
                            {getPingDisplay(latency)}
                        </span>
                        <span className="latency-label">Latency</span>
                    </div>
                    <div className="latency-controls">
                        <button
                            className="btn btn-sm btn-outline"
                            onClick={testLatency}
                            disabled={isTestingLatency}
                            title="Test latency now"
                        >
                            Test
                        </button>
                        <select
                            className="form-input form-select latency-mode-select"
                            value={latencyTestMode}
                            onChange={(e) => handleLatencyModeChange(e.target.value as LatencyTestMode)}
                        >
                            <option value="manual">Manual</option>
                            <option value="1s">Every 1s</option>
                            <option value="5s">Every 5s</option>
                            <option value="30s">Every 30s</option>
                            <option value="60s">Every 60s</option>
                        </select>
                    </div>
                </div>
            )}
        </div>
    )
}

