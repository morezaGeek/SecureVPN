import { useState, useEffect, useRef } from 'react'
import { useVpn } from '../context/VpnContext'
import { useTheme } from '../context/ThemeContext'
import { Sun, Moon, Bell, Shield, ShieldAlert, Ban, Globe, Network, Check, Save, Cpu } from 'lucide-react'
import UpdateButton from '../components/UpdateButton'
import CoreUpdatesPanel from '../components/CoreUpdatesPanel'
import IranRulesPanel from '../components/IranRulesPanel'
import TunnelDnsSettings from '../components/TunnelDnsSettings'
import { useUpdates } from '../context/UpdateContext'
import packageJson from '../../package.json'
import type { VpnCorePreference } from '../types'

export default function SettingsScreen() {
    const { settings, updateSettings, connectionState } = useVpn()
    const { theme, toggleTheme } = useTheme()
    const { coreVersions } = useUpdates()

    const [bypassDomainsInput, setBypassDomainsInput] = useState<string>('')
    const [bypassIpsInput, setBypassIpsInput] = useState<string>('')
    const [domainsSaved, setDomainsSaved] = useState<boolean>(false)
    const [ipsSaved, setIpsSaved] = useState<boolean>(false)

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
            <h2 className="card-title" style={{ marginBottom: 'var(--spacing-xl)' }}>Settings</h2>

            {/* Appearance Settings */}
            <div className="settings-section">
                <h3 className="settings-section-title">Appearance</h3>

                <div className="settings-row">
                    <div className="settings-label">
                        <span className="settings-label-text" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                            {theme === 'dark' ? <Moon size={18} /> : <Sun size={18} />}
                            Dark Mode
                        </span>
                        <span className="settings-label-description">Switch between dark and light themes</span>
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
                        <span className="settings-label-text">Start with Windows</span>
                        <span className="settings-label-description">Launch Secure VPN when Windows starts</span>
                    </div>
                    <label className="toggle">
                        <input
                            type="checkbox"
                            checked={settings.startWithWindows}
                            onChange={e => updateSettings({ startWithWindows: e.target.checked })}
                        />
                        <span className="toggle-slider"></span>
                    </label>
                </div>

                <div className="settings-row">
                    <div className="settings-label">
                        <span className="settings-label-text">Minimize to Tray</span>
                        <span className="settings-label-description">When minimized, hide to system tray instead of taskbar</span>
                    </div>
                    <label className="toggle">
                        <input
                            type="checkbox"
                            checked={settings.minimizeToTray}
                            onChange={e => updateSettings({ minimizeToTray: e.target.checked })}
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
                            <b>sing-box ({coreVersions.singbox || '1.14.10-lx.60'})</b>: Native single-core TUN for V2Ray, Hysteria2, TUIC v5, AnyTLS &amp; WireGuard.<br />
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
                        <option value="singbox">sing-box ({coreVersions.singbox || '1.14.10-lx.60'})</option>
                        <option value="xray">Xray-core ({coreVersions.xray || '26.12.22'}) + sing-box TUN</option>
                    </select>
                </div>

                <CoreUpdatesPanel />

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
            {/* About */}
            <div className="settings-section">
                <h3 className="settings-section-title">About</h3>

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
                            Cores: sing-box {coreVersions.singbox || '1.14.10-lx.60'} · Xray-core {coreVersions.xray || '26.12.22'}
                        </p>
                        <div style={{ marginTop: 'var(--spacing-md)' }}>
                            <UpdateButton />
                        </div>
                        <p style={{ color: 'var(--text-muted)', marginTop: 'var(--spacing-md)', fontSize: 13 }}>
                            A premium VPN client for Windows with support for<br />
                            VLESS, VMess, Trojan, Shadowsocks, Hysteria2, TUIC v5, AnyTLS, WireGuard &amp; OpenConnect.
                        </p>
                    </div>
                </div>
            </div>
        </div>
    )
}

