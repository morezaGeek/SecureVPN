import { useVpn } from '../context/VpnContext'
import { Power, ArrowUp, ArrowDown, Clock, Globe, Shield, MapPin, Zap, Cpu, Activity, HardDrive } from 'lucide-react'
import { formatBytes, formatBits, formatDuration } from '../types'
import { getFlag } from '../components/Flags'
import { useEffect, useState, useRef, useCallback } from 'react'
import { orderProfilesBySubscription } from '../utils/profilePresentation'
import ProfilePicker from '../components/ProfilePicker'
import SubscriptionBadge from '../components/SubscriptionBadge'

type LatencyTestMode = 'manual' | '1s' | '5s' | '30s' | '60s'

export default function HomeScreen() {
    const { connectionState, currentProfile, stats, originalIp, profiles, subscriptions, selectProfile, connect, disconnect, isFetchingOpenConnectGroups } = useVpn()
    const orderedProfiles = orderProfilesBySubscription(profiles, subscriptions)
    const [latency, setLatency] = useState<number | null>(null)
    const [isTestingLatency, setIsTestingLatency] = useState(false)
    const [latencyTestMode, setLatencyTestMode] = useState<LatencyTestMode>('manual')
    const latencyIntervalRef = useRef<ReturnType<typeof setInterval> | null>(null)

    // Check if current profile is V2ray protocol
    const isV2rayProtocol = currentProfile?.protocol &&
        ['vless', 'vmess', 'trojan', 'shadowsocks', 'hysteria2'].includes(currentProfile.protocol)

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

        // Reset latency when disconnected
        if (connectionState !== 'connected') {
            setLatency(null)
            setLatencyTestMode('manual')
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

    const handleToggleConnection = async () => {
        if (connectionState === 'disconnecting') return
        if (connectionState === 'connected' || connectionState === 'connecting') {
            await disconnect()
        } else {
            await connect()
        }
    }

    const getButtonClass = () => {
        switch (connectionState) {
            case 'connecting':
            case 'disconnecting':
                return 'connection-button connecting'
            case 'connected':
                return 'connection-button connected'
            default:
                return 'connection-button'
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
        if (isTestingLatency) return '...'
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

    return (
        <div className="home-screen">
            {/* Profile Selector - Shown when disconnected or error */}
            {profiles.length > 0 && (connectionState === 'disconnected' || connectionState === 'error') && (
                <div className="profile-selector-container">
                    <ProfilePicker profiles={orderedProfiles} subscriptions={subscriptions}
                        currentProfile={currentProfile} onSelect={selectProfile} />
                </div>
            )}

            {/* Connection Button Area */}
            <div className="connection-button-container">
                <button
                    type="button"
                    className={getButtonClass()}
                    onClick={handleToggleConnection}
                    disabled={(!currentProfile && connectionState === 'disconnected') || connectionState === 'disconnecting'}
                    aria-pressed={connectionState === 'connected' || connectionState === 'connecting'}
                    aria-label={connectionState === 'connected' ? 'Disconnect VPN' : connectionState === 'connecting' ? 'Cancel VPN connection' : 'Connect VPN'}
                    title={!currentProfile ? 'Select a profile first' : undefined}
                >
                    <Power strokeWidth={1.5} aria-hidden="true" />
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
                            {currentProfile.name}
                            {currentProfile.protocol === 'openconnect' && (currentProfile.openConnectGroupLabel || currentProfile.openConnectGroup)
                                ? ` • ${currentProfile.openConnectGroupLabel || currentProfile.openConnectGroup}`
                                : ''}
                            {detailEndpoint ? ` • ${detailEndpoint}` : ''}
                            {' '}<SubscriptionBadge profile={currentProfile} subscriptions={subscriptions} />
                        </p>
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
                        <div className="stat-label-compact">{stats.publicIp ? 'Public IP' : 'VPN IP'}</div>
                    </div>
                    <div className="stat-card stat-card-compact">
                        <MapPin size={12} className="stat-icon stat-icon-compact" />
                        <div style={{ marginTop: 4 }}>{getFlag(stats.countryCode || '', 28)}</div>
                        <div className="stat-label-compact">{stats.countryName || 'Location'}</div>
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
                            disabled={isTestingLatency || latencyTestMode !== 'manual'}
                            title="Test latency now"
                        >
                            Test
                        </button>
                        <select
                            className="form-input form-select latency-mode-select"
                            value={latencyTestMode}
                            onChange={(e) => setLatencyTestMode(e.target.value as LatencyTestMode)}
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

