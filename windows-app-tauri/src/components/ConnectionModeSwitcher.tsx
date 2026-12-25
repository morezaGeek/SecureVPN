import { Shield, Globe } from 'lucide-react'
import { useVpn } from '../context/VpnContext'
import type { ConnectionMode } from '../types'

interface ConnectionModeSwitcherProps {
    compact?: boolean
}

export default function ConnectionModeSwitcher({ compact = false }: ConnectionModeSwitcherProps) {
    const { settings, updateSettings, connectionState, currentProfile } = useVpn()
    const mode: ConnectionMode = settings.connectionMode === 'proxy' ? 'proxy' : 'vpn'
    const isLocked = connectionState !== 'disconnected' && connectionState !== 'error'
    const isVpnOnlyProtocol = currentProfile?.protocol === 'openconnect' || currentProfile?.protocol === 'ikev2'

    const selectMode = (next: ConnectionMode) => {
        if (isLocked || next === mode) return
        void updateSettings({ connectionMode: next })
    }

    const vpnTitle = isLocked
        ? 'Disconnect first to switch between VPN and Proxy mode'
        : 'Full system VPN tunnel (WinTun adapter)'
    const proxyTitle = isLocked
        ? 'Disconnect first to switch between VPN and Proxy mode'
        : 'Windows System Proxy (127.0.0.1:2080) — auto-restores original Windows proxy on disconnect or exit'

    return (
        <div className={compact ? 'mode-switcher-wrap compact' : 'mode-switcher-wrap'}>
            <div
                className={`${compact ? 'mode-switcher mode-switcher-compact' : 'mode-switcher'}${isLocked ? ' locked' : ''}`}
                role="group"
                aria-label="Connection mode"
                aria-disabled={isLocked}
            >
                <button
                    type="button"
                    className={`mode-switcher-btn${mode === 'vpn' ? ' active vpn-active' : ''}`}
                    onClick={() => selectMode('vpn')}
                    disabled={isLocked}
                    aria-pressed={mode === 'vpn'}
                    title={vpnTitle}
                >
                    <Shield size={compact ? 13 : 14} aria-hidden="true" />
                    <span>VPN</span>
                </button>
                <button
                    type="button"
                    className={`mode-switcher-btn${mode === 'proxy' ? ' active proxy-active' : ''}`}
                    onClick={() => selectMode('proxy')}
                    disabled={isLocked}
                    aria-pressed={mode === 'proxy'}
                    title={proxyTitle}
                >
                    <Globe size={compact ? 13 : 14} aria-hidden="true" />
                    <span>Proxy</span>
                </button>
            </div>
            {!compact && connectionState === 'connected' && (
                <p className="mode-switcher-hint" role="note">
                    Disconnect to switch between VPN and Proxy mode.
                </p>
            )}
            {!compact && connectionState !== 'connected' && mode === 'proxy' && isVpnOnlyProtocol && (
                <p className="mode-switcher-hint" role="note">
                    OpenConnect &amp; IKEv2 profiles always use VPN mode.
                </p>
            )}
        </div>
    )
}
