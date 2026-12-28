import { useState, useEffect, useRef } from 'react'
import { useVpn } from '../context/VpnContext'
import { useTheme } from '../context/ThemeContext'
import { useLanguage } from '../context/LanguageContext'
import { Sun, Moon, Bell, Shield, ShieldAlert, Ban, Globe, Network, Check, Save, Cpu, Lock, Share2, Layers, RefreshCw, Plus, X, Languages, KeyRound, Download, Upload } from 'lucide-react'
import UpdateButton from '../components/UpdateButton'
import CoreUpdatesPanel from '../components/CoreUpdatesPanel'
import IranRulesPanel from '../components/IranRulesPanel'
import TunnelDnsSettings from '../components/TunnelDnsSettings'
import { useUpdates } from '../context/UpdateContext'
import { encryptSvpnBackup, decryptSvpnBackup } from '../utils/svpnBackup'
import packageJson from '../../package.json'
import type { VpnCorePreference } from '../types'

export default function SettingsScreen() {
    const { settings, updateSettings, connectionState, profiles, currentProfile, subscriptions, addProfile, addSubscription } = useVpn()
    const { theme, toggleTheme } = useTheme()
    const { language, setLanguage, t } = useLanguage()
    const { coreVersions } = useUpdates()

    const [bypassDomainsInput, setBypassDomainsInput] = useState<string>('')
    const [bypassIpsInput, setBypassIpsInput] = useState<string>('')
    const [domainsSaved, setDomainsSaved] = useState<boolean>(false)
    const [ipsSaved, setIpsSaved] = useState<boolean>(false)
    const [lanIps, setLanIps] = useState<string[]>([])
    const [runningApps, setRunningApps] = useState<string[]>([])
    const [loadingApps, setLoadingApps] = useState<boolean>(false)
    const [customAppInput, setCustomAppInput] = useState<string>('')
    const [backupPassword, setBackupPassword] = useState<string>('')
    const [backupStatus, setBackupStatus] = useState<string>('')
    const [backupBusy, setBackupBusy] = useState<boolean>(false)
    const [autostartError, setAutostartError] = useState<string>('')

    const handleExportSvpn = async () => {
        const api = window.electronAPI
        if (!api) return
        if (backupPassword.length < 4) {
            setBackupStatus('Enter a password of at least 4 characters.')
            return
        }
        setBackupBusy(true)
        setBackupStatus('')
        try {
            const encrypted = await encryptSvpnBackup(profiles, subscriptions, backupPassword)
            const res = await api.showSaveDialog({
                title: 'Export Encrypted Backup (.svpn)',
                defaultPath: 'securevpn-backup.svpn',
                filters: [{ name: 'SecureVPN Encrypted Backup', extensions: ['svpn'] }]
            })
            if (!res.canceled && res.filePath) {
                const wr = await api.writeFile(res.filePath, encrypted)
                if (wr.success) {
                    setBackupStatus(`Encrypted backup saved (${profiles.length} profiles, ${subscriptions.length} subscriptions).`)
                } else {
                    setBackupStatus(`Failed to write backup: ${wr.error}`)
                }
            }
        } catch (err) {
            setBackupStatus(`Export error: ${String(err)}`)
        } finally {
            setBackupBusy(false)
        }
    }

    const handleImportSvpn = async () => {
        const api = window.electronAPI
        if (!api) return
        if (backupPassword.length < 4) {
            setBackupStatus('Enter the backup password (at least 4 characters) first.')
            return
        }
        setBackupBusy(true)
        setBackupStatus('')
        try {
            const res = await api.showOpenDialog({
                title: 'Restore Encrypted Backup (.svpn)',
                filters: [
                    { name: 'SecureVPN Encrypted Backup', extensions: ['svpn'] },
                    { name: 'All Files', extensions: ['*'] }
                ],
                properties: ['openFile']
            })
            if (!res.canceled && res.filePaths?.[0]) {
                const rd = await api.readFile(res.filePaths[0])
                if (!rd.success || !rd.content) {
                    setBackupStatus(`Failed to read file: ${rd.error}`)
                    return
                }
                const restored = await decryptSvpnBackup(rd.content, backupPassword)
                for (const p of restored.profiles) {
                    addProfile(p)
                }
                for (const s of restored.subscriptions) {
                    if (!subscriptions.some(existing => existing.url === s.url)) {
                        await addSubscription(s.url, s.name)
                    }
                }
                setBackupStatus(`Restored ${restored.profiles.length} profile(s) and ${restored.subscriptions.length} subscription(s).`)
            }
        } catch (err) {
            setBackupStatus(String(err instanceof Error ? err.message : err))
        } finally {
            setBackupBusy(false)
        }
    }

    useEffect(() => {
        if (settings.allowLan && window.electronAPI?.getLocalLanIps) {
            void window.electronAPI.getLocalLanIps().then(setLanIps)
        }
    }, [settings.allowLan])

    const refreshRunningApps = async () => {
        if (!window.electronAPI?.listRunningApps) return
        setLoadingApps(true)
        try {
            const apps = await window.electronAPI.listRunningApps()
            setRunningApps(apps)
        } finally {
            setLoadingApps(false)
        }
    }

    const addSplitApp = (raw: string) => {
        const clean = raw.trim()
        if (!clean) return
        const current = settings.splitTunnelApps || []
        if (current.some(a => a.toLowerCase() === clean.toLowerCase())) return
        void updateSettings({ splitTunnelApps: [...current, clean] })
    }

    const removeSplitApp = (target: string) => {
        const current = settings.splitTunnelApps || []
        void updateSettings({ splitTunnelApps: current.filter(a => a !== target) })
    }

    useEffect(() => {
        setBypassDomainsInput((settings.bypassDomains || []).join('\n'))
    }, [settings.bypassDomains])

    useEffect(() => {
        setBypassIpsInput((settings.bypassIps || []).join('\n'))
    }, [settings.bypassIps])

    const savedTimers = useRef<{ domains?: ReturnType<typeof setTimeout>; ips?: ReturnType<typeof setTimeout> }>({})
    const mounted = useRef(true)
    const [saveError, setSaveError] = useState('')
    useEffect(() => {
        mounted.current = true
        return () => {
            mounted.current = false
            Object.values(savedTimers.current).forEach(clearTimeout)
        }
    }, [])

    const markSaved = (kind: 'domains' | 'ips') => {
        const setter = kind === 'domains' ? setDomainsSaved : setIpsSaved
        if (savedTimers.current[kind]) clearTimeout(savedTimers.current[kind])
        setter(true)
        savedTimers.current[kind] = setTimeout(() => setter(false), 2500)
    }

    const sanitizeInputDomain = (d: string) => {
        return d.trim()
            .replace(/^https?:\/\//i, '')
            .split('/')[0]
            .split(':')[0]
            .replace(/^\*+\.?/, '')
            .replace(/^\.+/, '')
            .trim()
            .toLowerCase()
    }

    const saveDomains = async (value: string) => {
        const domains = value
            .split(/[\n,]+/)
            .map(sanitizeInputDomain)
            .filter(Boolean)
        const unique = Array.from(new Set(domains))
        const applied = await updateSettings({ bypassDomains: unique })
        if (!mounted.current) return
        setSaveError(applied ? '' : 'Settings saved. Reconnect to apply changes.')
        markSaved('domains')
    }

    const saveIps = async (value: string) => {
        const ips = value
            .split(/[\n,]+/)
            .map(ip => ip.trim())
            .filter(Boolean)
        const unique = Array.from(new Set(ips))
        const applied = await updateSettings({ bypassIps: unique })
        if (!mounted.current) return
        setSaveError(applied ? '' : 'Settings saved. Reconnect to apply changes.')
        markSaved('ips')
    }

    const handleDomainsBlur = () => {
        if (document.hasFocus?.() === false) return
        void saveDomains(bypassDomainsInput)
    }

    const handleIpsBlur = () => {
        if (document.hasFocus?.() === false) return
        void saveIps(bypassIpsInput)
    }

    return (
        <div>
            <h2 className="card-title" style={{ marginBottom: 'var(--spacing-xl)' }}>{t('settings.title')}</h2>

            {/* Appearance Settings */}
            <div className="settings-section">
                <h3 className="settings-section-title">{t('settings.appearance')}</h3>

                <div className="settings-row">
                    <div className="settings-label">
                        <label className="settings-label-text" htmlFor="app-language-select" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                            <Languages size={18} aria-hidden="true" />
                            {t('settings.language')}
                        </label>
                        <span className="settings-label-description" id="app-language-description">
                            {t('settings.languageDesc')}
                        </span>
                    </div>
                    <select
                        id="app-language-select"
                        aria-describedby="app-language-description"
                        className="form-input form-select"
                        style={{ width: 'auto' }}
                        value={language}
                        onChange={e => setLanguage(e.target.value === 'fa' ? 'fa' : 'en')}
                    >
                        <option value="en">English (LTR)</option>
                        <option value="fa">فارسی / Persian (RTL)</option>
                    </select>
                </div>

                <div className="settings-row">
                    <div className="settings-label">
                        <span className="settings-label-text" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                            {theme === 'dark' ? <Moon size={18} /> : <Sun size={18} />}
                            {t('settings.darkMode')}
                        </span>
                        <span className="settings-label-description">{t('settings.darkModeDesc')}</span>
                    </div>
                    <label className="toggle">
                        <input
                            type="checkbox"
                            checked={theme === 'dark'}
                            onChange={toggleTheme}
                        />
                        <span className="toggle-slider"></span>
                    </label>
                </div>
            </div>

            <div className="settings-section">
                <h3 className="settings-section-title">General</h3>

                <div className="settings-row">
                    <div className="settings-label">
                        <span className="settings-label-text" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                            <Bell size={18} />
                            Notifications
                        </span>
                        <span className="settings-label-description">Show system notifications on connect/disconnect</span>
                    </div>
                    <label className="toggle">
                        <input
                            type="checkbox"
                            checked={settings.notifications !== false}
                            onChange={e => updateSettings({ notifications: e.target.checked })}
                        />
                        <span className="toggle-slider"></span>
                    </label>
                </div>

                <div className="settings-row">
                    <div className="settings-label">
                        <label className="settings-label-text" htmlFor="start-with-windows">Start with Windows</label>
                        <span className="settings-label-description" id="start-with-windows-description">
                            Launch Secure VPN automatically (elevated, no UAC prompt) when you sign in to Windows
                        </span>
                        {autostartError && (
                            <span className="settings-label-description" role="alert" style={{ color: 'var(--error-red)', marginTop: '4px' }}>
                                {autostartError}
                            </span>
                        )}
                    </div>
                    <label className="toggle">
                        <input
                            id="start-with-windows"
                            type="checkbox"
                            role="switch"
                            aria-describedby="start-with-windows-description"
                            checked={settings.startWithWindows}
                            onChange={async e => {
                                setAutostartError('')
                                const ok = await updateSettings({ startWithWindows: e.target.checked })
                                if (!ok) {
                                    setAutostartError('Could not update Windows Task Scheduler startup entry. Run Secure VPN as Administrator and retry.')
                                }
                            }}
                        />
                        <span className="toggle-slider"></span>
                    </label>
                </div>

                <div className="settings-row">
                    <div className="settings-label">
                        <label className="settings-label-text" htmlFor="auto-connect">Auto-Connect on Startup</label>
                        <span className="settings-label-description" id="auto-connect-description">
                            Automatically connect to the last selected server when Secure VPN opens
                        </span>
                    </div>
                    <label className="toggle">
                        <input
                            id="auto-connect"
                            type="checkbox"
                            role="switch"
                            aria-describedby="auto-connect-description"
                            checked={settings.autoConnect === true}
                            onChange={e => { void updateSettings({ autoConnect: e.target.checked }) }}
                        />
                        <span className="toggle-slider"></span>
                    </label>
                </div>

                <div className="settings-row">
                    <div className="settings-label">
                        <label className="settings-label-text" htmlFor="minimize-to-tray-only">Minimize in System Tray only</label>
                        <span className="settings-label-description" id="minimize-to-tray-only-description">
                            When minimized, hide Secure VPN from the Windows taskbar and keep it running only in the system tray (click the tray icon to reopen)
                        </span>
                    </div>
                    <label className="toggle">
                        <input
                            id="minimize-to-tray-only"
                            type="checkbox"
                            role="switch"
                            aria-describedby="minimize-to-tray-only-description"
                            checked={settings.minimizeToTrayOnly === true}
                            onChange={e => { void updateSettings({ minimizeToTrayOnly: e.target.checked }) }}
                        />
                        <span className="toggle-slider"></span>
                    </label>
                </div>
            </div>

            {/* Connection Settings */}
            <div className="settings-section">
                <h3 className="settings-section-title">Connection</h3>

                <div className="settings-row">
                    <div className="settings-label">
                        <label className="settings-label-text" htmlFor="vpn-core-select" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                            <Cpu size={18} />
                            VPN Core Engine (Dual-Core)
                        </label>
                        <span className="settings-label-description" id="vpn-core-description">
                            <b>Auto (Recommended)</b>: Uses Xray-core for XHTTP and sing-box for all other protocols.<br />
                            <b>sing-box ({coreVersions.singbox || '1.14.11-lx.62'})</b>: Native single-core TUN for V2Ray, Hysteria2, TUIC v5, AnyTLS &amp; WireGuard.<br />
                            <b>Xray-core ({coreVersions.xray || '26.12.22'})</b>: Uses Xray for VLESS/VMess/Trojan/SS/WireGuard with sing-box WinTun bridge (Hysteria2/TUIC/AnyTLS stay on sing-box).
                        </span>
                    </div>
                    <select
                        id="vpn-core-select"
                        aria-describedby="vpn-core-description"
                        className="form-input form-select"
                        style={{ width: 'auto' }}
                        value={settings.vpnCore || 'auto'}
                        onChange={e => { void updateSettings({ vpnCore: e.target.value as VpnCorePreference }) }}
                    >
                        <option value="auto">Auto (Xray for XHTTP, sing-box for rest)</option>
                        <option value="singbox">sing-box ({coreVersions.singbox || '1.14.11-lx.62'})</option>
                        <option value="xray">Xray-core ({coreVersions.xray || '26.12.22'}) + sing-box TUN</option>
                    </select>
                </div>

                <CoreUpdatesPanel />

                <div className="settings-row">
                    <div className="settings-label">
                        <label className="settings-label-text" htmlFor="auto-failover">Smart Auto-Failover</label>
                        <span className="settings-label-description" id="auto-failover-description">
                            Stay on your selected server while healthy. Automatically switches to a working backup server in your subscription only if the current server times out for ~10 seconds, and notifies you which server took over
                        </span>
                    </div>
                    <label className="toggle">
                        <input
                            id="auto-failover"
                            type="checkbox"
                            role="switch"
                            aria-describedby="auto-failover-description"
                            checked={settings.autoFailover === true}
                            onChange={e => { void updateSettings({ autoFailover: e.target.checked }) }}
                        />
                        <span className="toggle-slider"></span>
                    </label>
                </div>

                {/* Combined Iran & Private IP Bypass Switch */}
                <div className="settings-row">
                    <div className="settings-label">
                        <span className="settings-label-text" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                            <Shield size={18} />
                            Bypass Iranian Websites & Local LAN (Split Tunneling)
                        </span>
                        <span className="settings-label-description">
                            Route Iranian government, banking &amp; payment portals, Iran-hosted IPs/CDNs, and private LAN networks (10.x, 192.168.x) directly while keeping foreign-hosted .ir domains on VPN
                        </span>
                    </div>
                    <label className="toggle">
                        <input
                            type="checkbox"
                            checked={settings.bypassIranRoutes || false}
                            onChange={e => {
                                const val = e.target.checked
                                updateSettings({
                                    bypassIranRoutes: val,
                                    bypassPrivateIps: val
                                })
                            }}
                        />
                        <span className="toggle-slider"></span>
                    </label>
                </div>

                <div className="settings-row">
                    <div className="settings-label">
                        <label className="settings-label-text" htmlFor="block-ads" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                            <Ban size={18} aria-hidden="true" />
                            Block Ads &amp; Trackers
                        </label>
                        <span className="settings-label-description" id="block-ads-description">
                            Reject global and Iranian advertising domains and ad-server IPs at both DNS and routing layers
                        </span>
                    </div>
                    <label className="toggle">
                        <input
                            id="block-ads"
                            type="checkbox"
                            role="switch"
                            aria-describedby="block-ads-description"
                            checked={settings.blockAds === true}
                            onChange={e => { void updateSettings({ blockAds: e.target.checked }) }}
                        />
                        <span className="toggle-slider"></span>
                    </label>
                </div>

                <div className="settings-row">
                    <div className="settings-label">
                        <label className="settings-label-text" htmlFor="block-malware" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                            <ShieldAlert size={18} aria-hidden="true" />
                            Block Malware, Phishing &amp; Cryptominers
                        </label>
                        <span className="settings-label-description" id="block-malware-description">
                            Reject known phishing, malware, and cryptominer domains and IPs automatically
                        </span>
                    </div>
                    <label className="toggle">
                        <input
                            id="block-malware"
                            type="checkbox"
                            role="switch"
                            aria-describedby="block-malware-description"
                            checked={settings.blockMalware === true}
                            onChange={e => { void updateSettings({ blockMalware: e.target.checked }) }}
                        />
                        <span className="toggle-slider"></span>
                    </label>
                </div>

                <IranRulesPanel />

                <div className="settings-row">
                    <div className="settings-label">
                        <span className="settings-label-text">TCP No Delay</span>
                        <span className="settings-label-description">Disable Nagle's algorithm for lower latency</span>
                    </div>
                    <label className="toggle">
                        <input
                            type="checkbox"
                            checked={settings.tcpNoDelay}
                            onChange={e => updateSettings({ tcpNoDelay: e.target.checked })}
                        />
                        <span className="toggle-slider"></span>
                    </label>
                </div>

                <div className="settings-row">
                    <div className="settings-label">
                        <span className="settings-label-text">Buffer Size</span>
                        <span className="settings-label-description">Network buffer size for data transfer</span>
                    </div>
                    <select
                        className="form-input form-select"
                        style={{ width: 'auto' }}
                        value={settings.bufferSize}
                        onChange={e => updateSettings({ bufferSize: parseInt(e.target.value) })}
                    >
                        <option value={524288}>512 KB</option>
                        <option value={1048576}>1 MB</option>
                        <option value={2097152}>2 MB (Default)</option>
                        <option value={4194304}>4 MB</option>
                        <option value={8388608}>8 MB</option>
                    </select>
                </div>

                <div className="settings-row">
                    <div className="settings-label">
                        <span className="settings-label-text">TUN Stack Mode</span>
                        <span className="settings-label-description">
                            <b>Mixed (Default)</b>: Full TCP speed + UDP via gVisor.<br/>
                            <b>System</b>: Maximum speed (requires wintun driver).<br/>
                            <b>gVisor</b>: User-space stack (lower speed, higher CPU).
                        </span>
                    </div>
                    <select
                        className="form-input form-select"
                        style={{ width: 'auto' }}
                        value={settings.tunStack || 'system'}
                        onChange={e => updateSettings({ tunStack: e.target.value as any })}
                    >
                        <option value="system">System (Recommended - Native Speed)</option>
                        <option value="mixed">Mixed</option>
                        <option value="gvisor">gVisor</option>
                    </select>
                </div>
            </div>

            <div className="settings-section">
                <h3 className="settings-section-title">Anti-Censorship &amp; Chaining</h3>

                <div className="settings-row">
                    <div className="settings-label">
                        <label className="settings-label-text" htmlFor="tls-fragment">TLS Fragment (Anti-DPI)</label>
                        <span className="settings-label-description" id="tls-fragment-description">
                            Splits TLS ClientHello packets to bypass SNI-based DPI filtering (uses native sing-box 1.14 TLS fragment and Xray 26.12 finalmask.tcp)
                        </span>
                    </div>
                    <label className="toggle">
                        <input
                            id="tls-fragment"
                            type="checkbox"
                            role="switch"
                            aria-describedby="tls-fragment-description"
                            checked={settings.tlsFragment === true}
                            onChange={e => { void updateSettings({ tlsFragment: e.target.checked }) }}
                        />
                        <span className="toggle-slider"></span>
                    </label>
                </div>

                {settings.tlsFragment && (
                    <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr 1fr', gap: 'var(--spacing-md)', padding: '8px 0 12px' }}>
                        <div className="form-group" style={{ marginBottom: 0 }}>
                            <label className="form-label" htmlFor="tls-frag-length">Fragment Length (bytes)</label>
                            <input
                                id="tls-frag-length"
                                type="text"
                                className="form-input"
                                value={settings.tlsFragmentLength || '10-50'}
                                onChange={e => { void updateSettings({ tlsFragmentLength: e.target.value }) }}
                            />
                        </div>
                        <div className="form-group" style={{ marginBottom: 0 }}>
                            <label className="form-label" htmlFor="tls-frag-interval">Interval (ms)</label>
                            <input
                                id="tls-frag-interval"
                                type="text"
                                className="form-input"
                                value={settings.tlsFragmentInterval || '10-20'}
                                onChange={e => { void updateSettings({ tlsFragmentInterval: e.target.value }) }}
                            />
                        </div>
                        <div className="form-group" style={{ marginBottom: 0 }}>
                            <label className="form-label" htmlFor="tls-frag-packets">Packets</label>
                            <select
                                id="tls-frag-packets"
                                className="form-input form-select"
                                value={settings.tlsFragmentPackets || 'tlshello'}
                                onChange={e => { void updateSettings({ tlsFragmentPackets: e.target.value }) }}
                            >
                                <option value="tlshello">tlshello (Recommended)</option>
                                <option value="1-3">1-3 (Aggressive)</option>
                                <option value="1-5">1-5</option>
                            </select>
                        </div>
                    </div>
                )}

                {settings.tlsFragment && (
                    <div className="settings-row">
                        <div className="settings-label">
                            <label className="settings-label-text" htmlFor="tls-record-fragment">TLS Record Fragment (sing-box)</label>
                            <span className="settings-label-description" id="tls-record-fragment-description">
                                Additionally fragments TLS records at the record layer for stricter DPI networks
                            </span>
                        </div>
                        <label className="toggle">
                            <input
                                id="tls-record-fragment"
                                type="checkbox"
                                role="switch"
                                aria-describedby="tls-record-fragment-description"
                                checked={settings.tlsRecordFragment === true}
                                onChange={e => { void updateSettings({ tlsRecordFragment: e.target.checked }) }}
                            />
                            <span className="toggle-slider"></span>
                        </label>
                    </div>
                )}

                <div className="settings-row">
                    <div className="settings-label">
                        <label className="settings-label-text" htmlFor="chain-proxy-select">Proxy Chaining / WARP Relay (Multi-Hop)</label>
                        <span className="settings-label-description" id="chain-proxy-description">
                            Route your selected VPN server through an entry relay (e.g., VLESS entry -&gt; WireGuard/WARP exit or double-hop chain)
                        </span>
                    </div>
                    <select
                        id="chain-proxy-select"
                        aria-describedby="chain-proxy-description"
                        className="form-input form-select"
                        style={{ width: 'auto', maxWidth: '240px' }}
                        value={settings.chainProxyProfileId || ''}
                        onChange={e => { void updateSettings({ chainProxyProfileId: e.target.value }) }}
                    >
                        <option value="">Off (Direct)</option>
                        {profiles
                            .filter(p => p.protocol !== 'openconnect' && p.protocol !== 'ikev2' && p.id !== currentProfile?.id)
                            .map(p => (
                                <option key={p.id} value={p.id}>
                                    {p.name} ({p.protocol.toUpperCase()})
                                </option>
                            ))}
                    </select>
                </div>
            </div>

            {/* Network & Security (Phase 4) */}
            <div className="settings-section">
                <h3 className="settings-section-title">Network &amp; Security</h3>

                <div className="settings-row">
                    <div className="settings-label">
                        <label className="settings-label-text" htmlFor="kill-switch" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                            <Lock size={18} aria-hidden="true" />
                            Dynamic WFP Kill Switch
                        </label>
                        <span className="settings-label-description" id="kill-switch-description">
                            Blocks all non-VPN traffic at the Windows kernel firewall layer while connected (requires Administrator). Uses a dynamic WFP session so internet access automatically restores if the app exits.
                        </span>
                    </div>
                    <label className="toggle">
                        <input
                            id="kill-switch"
                            type="checkbox"
                            role="switch"
                            aria-describedby="kill-switch-description"
                            checked={settings.killSwitch === true}
                            onChange={e => { void updateSettings({ killSwitch: e.target.checked }) }}
                        />
                        <span className="toggle-slider"></span>
                    </label>
                </div>

                <div className="settings-row">
                    <div className="settings-label">
                        <label className="settings-label-text" htmlFor="allow-lan" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                            <Share2 size={18} aria-hidden="true" />
                            Allow LAN (Share VPN on Local Network)
                        </label>
                        <span className="settings-label-description" id="allow-lan-description">
                            Expose an HTTP/SOCKS5 proxy on your local network so phones, TVs, and consoles can share this PC&apos;s VPN connection (Private Firewall rule auto-cleaned on disconnect).
                        </span>
                    </div>
                    <label className="toggle">
                        <input
                            id="allow-lan"
                            type="checkbox"
                            role="switch"
                            aria-describedby="allow-lan-description"
                            checked={settings.allowLan === true}
                            onChange={e => { void updateSettings({ allowLan: e.target.checked }) }}
                        />
                        <span className="toggle-slider"></span>
                    </label>
                </div>

                {settings.allowLan && (
                    <div style={{ background: 'var(--bg-card)', padding: '12px 14px', borderRadius: '10px', border: '1px solid var(--border-color)', marginBottom: 'var(--spacing-md)' }}>
                        <div style={{ display: 'flex', alignItems: 'center', gap: '12px', flexWrap: 'wrap' }}>
                            <label className="form-label" htmlFor="lan-proxy-port" style={{ margin: 0 }}>LAN Proxy Port</label>
                            <input
                                id="lan-proxy-port"
                                type="number"
                                min={1024}
                                max={65535}
                                className="form-input"
                                style={{ width: '110px' }}
                                value={settings.lanProxyPort || 10808}
                                onChange={e => {
                                    const port = parseInt(e.target.value, 10)
                                    if (Number.isFinite(port) && port >= 1024 && port <= 65535) {
                                        void updateSettings({ lanProxyPort: port })
                                    }
                                }}
                            />
                            <span style={{ fontSize: 12, color: 'var(--text-secondary)', fontFamily: 'monospace' }}>
                                {lanIps.length > 0
                                    ? lanIps.map(ip => `${ip}:${settings.lanProxyPort || 10808}`).join(' · ')
                                    : `0.0.0.0:${settings.lanProxyPort || 10808}`}
                            </span>
                        </div>
                    </div>
                )}

                <div className="settings-row">
                    <div className="settings-label">
                        <label className="settings-label-text" htmlFor="split-tunnel-mode" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                            <Layers size={18} aria-hidden="true" />
                            Per-App Split Tunneling (Windows)
                        </label>
                        <span className="settings-label-description" id="split-tunnel-description">
                            Route specific Windows applications directly (bypass VPN) or route only selected applications through the VPN tunnel (TUN mode).
                        </span>
                    </div>
                    <select
                        id="split-tunnel-mode"
                        aria-describedby="split-tunnel-description"
                        className="form-input form-select"
                        style={{ width: 'auto' }}
                        value={settings.splitTunnelMode || 'off'}
                        onChange={e => {
                            const nextMode = e.target.value as 'off' | 'exclude' | 'include'
                            void updateSettings({ splitTunnelMode: nextMode })
                            if (nextMode !== 'off' && runningApps.length === 0) {
                                void refreshRunningApps()
                            }
                        }}
                    >
                        <option value="off">Off (All apps use VPN)</option>
                        <option value="exclude">Exclude selected apps (Bypass VPN)</option>
                        <option value="include">Include only selected apps (VPN only)</option>
                    </select>
                </div>

                {settings.splitTunnelMode && settings.splitTunnelMode !== 'off' && (
                    <div style={{ background: 'var(--bg-card)', padding: '14px', borderRadius: '10px', border: '1px solid var(--border-color)', marginBottom: 'var(--spacing-md)' }}>
                        <div style={{ display: 'flex', gap: '8px', marginBottom: '10px' }}>
                            <input
                                type="text"
                                className="form-input"
                                aria-label="Application executable name or path"
                                placeholder="e.g. chrome.exe or C:\Games\game.exe"
                                value={customAppInput}
                                onChange={e => setCustomAppInput(e.target.value)}
                                onKeyDown={e => {
                                    if (e.key === 'Enter' && customAppInput.trim()) {
                                        e.preventDefault()
                                        addSplitApp(customAppInput)
                                        setCustomAppInput('')
                                    }
                                }}
                            />
                            <button
                                type="button"
                                className="btn btn-primary"
                                onClick={() => {
                                    if (customAppInput.trim()) {
                                        addSplitApp(customAppInput)
                                        setCustomAppInput('')
                                    }
                                }}
                            >
                                <Plus size={14} aria-hidden="true" /> Add
                            </button>
                            <button
                                type="button"
                                className="btn btn-secondary"
                                onClick={() => void refreshRunningApps()}
                                disabled={loadingApps}
                                title="Refresh running Windows processes"
                            >
                                <RefreshCw size={14} className={loadingApps ? 'spin-animation' : ''} aria-hidden="true" />
                                Running Apps
                            </button>
                        </div>

                        {(settings.splitTunnelApps || []).length > 0 && (
                            <div style={{ display: 'flex', flexWrap: 'wrap', gap: '6px', marginBottom: '10px' }}>
                                {(settings.splitTunnelApps || []).map(app => (
                                    <span
                                        key={app}
                                        style={{
                                            display: 'inline-flex',
                                            alignItems: 'center',
                                            gap: '6px',
                                            padding: '4px 10px',
                                            borderRadius: '999px',
                                            background: 'rgba(59,130,246,0.16)',
                                            border: '1px solid rgba(59,130,246,0.35)',
                                            fontSize: 12,
                                            fontFamily: 'monospace'
                                        }}
                                    >
                                        {app}
                                        <button
                                            type="button"
                                            aria-label={`Remove ${app}`}
                                            onClick={() => removeSplitApp(app)}
                                            style={{ background: 'none', border: 'none', color: 'inherit', cursor: 'pointer', padding: 0, display: 'inline-flex' }}
                                        >
                                            <X size={12} aria-hidden="true" />
                                        </button>
                                    </span>
                                ))}
                            </div>
                        )}

                        {runningApps.length > 0 && (
                            <div style={{ maxHeight: '130px', overflowY: 'auto', display: 'flex', flexWrap: 'wrap', gap: '6px', paddingTop: '6px', borderTop: '1px solid var(--border-color)' }}>
                                {runningApps.map(app => {
                                    const selected = (settings.splitTunnelApps || []).some(a => a.toLowerCase() === app.toLowerCase())
                                    return (
                                        <button
                                            key={app}
                                            type="button"
                                            className={`btn ${selected ? 'btn-primary' : 'btn-secondary'}`}
                                            style={{ padding: '3px 8px', fontSize: 11, fontFamily: 'monospace' }}
                                            onClick={() => selected ? removeSplitApp(app) : addSplitApp(app)}
                                        >
                                            {selected ? '✓ ' : '+ '}{app}
                                        </button>
                                    )
                                })}
                            </div>
                        )}
                    </div>
                )}
            </div>

            <div className="settings-section">
                <h3 className="settings-section-title">IP Routing</h3>
                <div className="settings-row">
                    <div className="settings-label">
                        <label className="settings-label-text" htmlFor="prefer-ipv6">Prefer IPv6</label>
                        <span className="settings-label-description" id="prefer-ipv6-description">
                            Prefer IPv6 when available. Off blocks IPv6 while connected. Reconnect to apply.
                            OpenConnect uses IPv4.
                        </span>
                    </div>
                    <label className="toggle">
                        <input id="prefer-ipv6" type="checkbox" checked={settings.preferIpv6}
                            aria-describedby="prefer-ipv6-description"
                            onChange={event => { void updateSettings({ preferIpv6: event.target.checked }) }} />
                        <span className="toggle-slider" />
                    </label>
                </div>
            </div>

            <div className="settings-section">
                <h3 className="settings-section-title">XHTTP</h3>
                <div className="settings-row">
                    <div className="settings-label">
                        <label className="settings-label-text" htmlFor="force-xhttp-stream-up">Use stream-up for auto mode</label>
                        <span className="settings-label-description" id="force-xhttp-stream-up-description">
                            XHTTP links set to auto connect with stream-up, which opens connections and uploads faster.
                            Modes set by the server or on a profile are kept. Turn off if a server only accepts packet-up.
                        </span>
                    </div>
                    <label className="toggle">
                        <input id="force-xhttp-stream-up" type="checkbox" checked={settings.forceXhttpStreamUp}
                            aria-describedby="force-xhttp-stream-up-description"
                            onChange={event => { void updateSettings({ forceXhttpStreamUp: event.target.checked }) }} />
                        <span className="toggle-slider" />
                    </label>
                </div>
            </div>

            <TunnelDnsSettings />

            {/* Custom Bypass Lists (Direct Routing) */}
            <div className="settings-section">
                <h3 className="settings-section-title" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                    <Shield size={18} />
                    Custom Bypass Rules
                </h3>

                {/* Custom Domains Bypass List */}
                <div style={{ marginTop: 'var(--spacing-lg)', background: 'var(--bg-card)', padding: '16px', borderRadius: '12px', border: '1px solid var(--border-color)' }}>
                    <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '8px' }}>
                        <label className="form-label" style={{ display: 'flex', alignItems: 'center', gap: '6px', margin: 0, fontWeight: 600 }}>
                            <Globe size={16} />
                            Custom Bypass Domains
                        </label>

                        <button
                            type="button"
                            aria-label="Save bypass domains"
                            onClick={() => saveDomains(bypassDomainsInput)}
                            style={{
                                display: 'inline-flex',
                                alignItems: 'center',
                                gap: '6px',
                                padding: '4px 12px',
                                fontSize: '12px',
                                fontWeight: 600,
                                borderRadius: '6px',
                                border: 'none',
                                cursor: 'pointer',
                                background: domainsSaved ? 'var(--accent-green)' : 'var(--accent-primary)',
                                color: '#fff',
                                transition: 'all 0.15s ease'
                            }}
                        >
                            {domainsSaved ? <Check size={14} /> : <Save size={14} />}
                            {domainsSaved ? (connectionState === 'connected' && !saveError ? 'Applied Live!' : 'Saved') : 'Save'}
                        </button>
                    </div>

                    <span className="settings-label-description" style={{ display: 'block', marginBottom: '10px', fontSize: 12 }}>
                        Domains entered here and all their subdomains (e.g. <code>*.domain.com</code>) will bypass the VPN automatically. Enter one domain per line (e.g. <code>soft98.ir</code> or <code>mycompany.local</code>).
                    </span>

                    <textarea
                        aria-label="Bypass domains"
                        className="form-input"
                        rows={4}
                        placeholder={`example.com\n.local\nsub.internal-service.net`}
                        style={{ fontFamily: 'monospace', fontSize: 13, resize: 'vertical', width: '100%', boxSizing: 'border-box' }}
                        value={bypassDomainsInput}
                        onChange={e => setBypassDomainsInput(e.target.value)}
                        onBlur={handleDomainsBlur}
                    />
                    <div style={{ display: 'flex', justifyContent: 'space-between', marginTop: '6px', fontSize: 11, color: 'var(--text-muted)' }}>
                        <span>Saved Domains: {(settings.bypassDomains || []).length}</span>
                        <span>Auto-saved on blur or click save</span>
                    </div>
                </div>

                {/* Custom IPs Bypass List */}
                <div style={{ marginTop: 'var(--spacing-lg)', background: 'var(--bg-card)', padding: '16px', borderRadius: '12px', border: '1px solid var(--border-color)' }}>
                    <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '8px' }}>
                        <label className="form-label" style={{ display: 'flex', alignItems: 'center', gap: '6px', margin: 0, fontWeight: 600 }}>
                            <Network size={16} />
                            Custom Bypass IPs & Subnets
                        </label>

                        <button
                            type="button"
                            aria-label="Save bypass IPs"
                            onClick={() => saveIps(bypassIpsInput)}
                            style={{
                                display: 'inline-flex',
                                alignItems: 'center',
                                gap: '6px',
                                padding: '4px 12px',
                                fontSize: '12px',
                                fontWeight: 600,
                                borderRadius: '6px',
                                border: 'none',
                                cursor: 'pointer',
                                background: ipsSaved ? 'var(--accent-green)' : 'var(--accent-primary)',
                                color: '#fff',
                                transition: 'all 0.15s ease'
                            }}
                        >
                            {ipsSaved ? <Check size={14} /> : <Save size={14} />}
                            {ipsSaved ? (connectionState === 'connected' && !saveError ? 'Applied Live!' : 'Saved') : 'Save'}
                        </button>
                    </div>

                    <span className="settings-label-description" style={{ display: 'block', marginBottom: '10px', fontSize: 12 }}>
                        IP addresses or CIDR subnets entered here will bypass the VPN tunnel. Enter one per line (e.g. <code>1.1.1.1</code> or <code>10.50.0.0/16</code>).
                    </span>

                    <textarea
                        aria-label="Bypass IPs and subnets"
                        className="form-input"
                        rows={4}
                        placeholder={`1.1.1.1\n10.50.0.0/16\n192.168.10.5`}
                        style={{ fontFamily: 'monospace', fontSize: 13, resize: 'vertical', width: '100%', boxSizing: 'border-box' }}
                        value={bypassIpsInput}
                        onChange={e => setBypassIpsInput(e.target.value)}
                        onBlur={handleIpsBlur}
                    />
                    <div style={{ display: 'flex', justifyContent: 'space-between', marginTop: '6px', fontSize: 11, color: 'var(--text-muted)' }}>
                        <span>Saved IPs/Subnets: {(settings.bypassIps || []).length}</span>
                        <span>Auto-saved on blur or click save</span>
                    </div>
                </div>
            </div>

            {saveError && <p role="status" style={{ color: 'var(--warning)' }}>{saveError}</p>}

            {/* Encrypted Backup & Restore (.svpn) */}
            <div className="settings-section">
                <h3 className="settings-section-title" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                    <KeyRound size={18} aria-hidden="true" />
                    {t('settings.backupRestore')}
                </h3>
                <div style={{ background: 'var(--bg-card)', padding: '16px', borderRadius: '12px', border: '1px solid var(--border-color)' }}>
                    <p className="settings-label-description" style={{ marginBottom: '12px', fontSize: 12 }}>
                        {t('settings.backupDesc')}
                    </p>
                    <div style={{ display: 'flex', gap: '8px', flexWrap: 'wrap', alignItems: 'center' }}>
                        <input
                            id="svpn-backup-password"
                            type="password"
                            className="form-input"
                            style={{ flex: '1 1 220px' }}
                            placeholder={t('settings.backupPassword')}
                            aria-label={t('settings.backupPassword')}
                            value={backupPassword}
                            onChange={e => setBackupPassword(e.target.value)}
                        />
                        <button type="button" className="btn btn-primary" disabled={backupBusy} onClick={() => void handleExportSvpn()}>
                            <Upload size={15} aria-hidden="true" />
                            {t('settings.exportSvpn')}
                        </button>
                        <button type="button" className="btn btn-secondary" disabled={backupBusy} onClick={() => void handleImportSvpn()}>
                            <Download size={15} aria-hidden="true" />
                            {t('settings.importSvpn')}
                        </button>
                    </div>
                    {backupStatus && (
                        <p role="status" style={{ marginTop: '10px', marginBottom: 0, fontSize: 12, color: 'var(--text-secondary)' }}>
                            {backupStatus}
                        </p>
                    )}
                </div>
            </div>

            {/* About */}
            <div className="settings-section">
                <h3 className="settings-section-title">{t('settings.about')}</h3>

                <div className="card">
                    <div style={{ textAlign: 'center' }}>
                        <h3 style={{
                            fontSize: 22,
                            fontWeight: 700,
                            color: 'var(--text-primary)',
                            letterSpacing: '-0.3px',
                            marginBottom: 'var(--spacing-xs)'
                        }}>
                            Secure VPN
                        </h3>
                        <p style={{ color: 'var(--text-secondary)' }}>Version {packageJson.version}</p>
                        <p style={{ color: 'var(--text-muted)', fontSize: 12, marginTop: 4 }}>
                            Cores: sing-box {coreVersions.singbox || '1.14.11-lx.61'} · Xray-core {coreVersions.xray || '26.12.22'}
                        </p>
                        <div style={{ marginTop: 'var(--spacing-md)' }}>
                            <UpdateButton />
                        </div>
                        <p style={{ color: 'var(--text-muted)', marginTop: 'var(--spacing-md)', fontSize: 13 }}>
                            A premium VPN client for Windows with support for<br />
                            VLESS, VMess, Trojan, Shadowsocks, Hysteria2, TUIC v5, AnyTLS, WireGuard, IKEv2 &amp; OpenConnect.
                        </p>
                    </div>
                </div>
            </div>
        </div>
    )
}

