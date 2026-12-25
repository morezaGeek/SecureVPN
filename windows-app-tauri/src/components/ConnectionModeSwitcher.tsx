import { Shield, Globe } from 'lucide-react'
import { useVpn } from '../context/VpnContext'
import type { ConnectionMode } from '../types'

interface ConnectionModeSwitcherProps {
    compact?: boolean
}

export default function ConnectionModeSwitcher({ compact = false }: ConnectionModeSwitcherProps) {
    const { settings, updateSettings, connectionState, currentProfile } = useVpn()
    const mode: ConnectionMode = settings.connectionMode === 'proxy' ? 'proxy' : 'vpn'
    const isBusy = connectionState === 'connecting' || connectionState === 'disconnecting'
    const isOpenConnect = currentProfile?.protocol === 'openconnect'

    const selectMode = (next: ConnectionMode) => {
        if (isBusy || next === mode) return
        void updateSettings({ connectionMode: next })
    }

    return (
        <div className={compact ? 'mode-switcher-wrap compact' : 'mode-switcher-wrap'}>
            <div
                className={compact ? 'mode-switcher mode-switcher-compact' : 'mode-switcher'}
                role="group"
                aria-label="Connection mode"
            >
                <button
                    type="button"
                    className={`mode-switcher-btn${mode === 'vpn' ? ' active vpn-active' : ''}`}
                    onClick={() => selectMode('vpn')}
                    disabled={isBusy}
                    aria-pressed={mode === 'vpn'}
                    title="Full system VPN tunnel (WinTun adapter)"
                >
                    <Shield size={compact ? 13 : 14} aria-hidden="true" />
                    <span>VPN</span>
                </button>
                <button
                    type="button"
                    className={`mode-switcher-btn${mode === 'proxy' ? ' active proxy-active' : ''}`}
                    onClick={() => selectMode('proxy')}
                    disabled={isBusy}
                    aria-pressed={mode === 'proxy'}
                    title="Windows System Proxy (127.0.0.1:2080) — auto-restores original Windows proxy on disconnect or exit"
                >
                    <Globe size={compact ? 13 : 14} aria-hidden="true" />
                    <span>Proxy</span>
                </button>
            </div>
            {!compact && mode === 'proxy' && isOpenConnect && (
                <p className="mode-switcher-hint" role="note">
                    OpenConnect profiles always use VPN (TUN) mode.
                </p>
            )}
        </div>
    )
}
