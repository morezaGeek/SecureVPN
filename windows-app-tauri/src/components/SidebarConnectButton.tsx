import { useId } from 'react'
import { Power } from 'lucide-react'
import { useVpn } from '../context/VpnContext'
import { detectCountryCode, stripFlagEmojis } from '../utils/flags'
import { getFlag } from './Flags'
import ConnectionModeSwitcher from './ConnectionModeSwitcher'

export default function SidebarConnectButton() {
    const {
        connectionState,
        currentProfile,
        failoverNotice,
        failoverProbing,
        settings,
        stats,
        connect,
        disconnect,
        isFetchingOpenConnectGroups
    } = useVpn()

    const descId = useId()
    const isConnected = connectionState === 'connected'
    const isTransitioning = connectionState === 'connecting' || connectionState === 'disconnecting' || isFetchingOpenConnectGroups
    const isError = connectionState === 'error'
    const isDisabled = (!currentProfile && connectionState === 'disconnected') || connectionState === 'disconnecting'

    const handleToggle = async () => {
        if (isDisabled) return
        if (connectionState === 'connected' || connectionState === 'connecting') {
            await disconnect()
        } else {
            await connect()
        }
    }

    const statusLabel = isFetchingOpenConnectGroups
        ? 'Groups…'
        : failoverProbing
            ? 'Failover…'
            : connectionState === 'connecting'
                ? 'Connecting…'
                : connectionState === 'disconnecting'
                    ? 'Disconnecting…'
                    : connectionState === 'connected'
                        ? (failoverNotice ? 'Failover' : 'Connected')
                        : isError
                            ? 'Retry'
                            : 'Connect'

    const stateClass = isTransitioning
        ? 'connecting'
        : isConnected
            ? 'connected'
            : isError
                ? 'error'
                : 'disconnected'

    const currentCc = currentProfile
        ? detectCountryCode(currentProfile.name, currentProfile.countryCode, currentProfile.serverAddress)
        : ''

    const profileSubtitle = currentProfile
        ? (currentCc ? stripFlagEmojis(currentProfile.name) : currentProfile.name)
        : 'Select a profile'

    const activeMode = connectionState === 'connected'
        ? (stats.connectionMode || (currentProfile?.protocol === 'openconnect' ? 'vpn' : settings.connectionMode || 'vpn'))
        : (settings.connectionMode || 'vpn')
    const modeName = activeMode === 'proxy' ? 'Proxy' : 'VPN'

    const actionTooltip = !currentProfile && connectionState === 'disconnected'
        ? 'Select a profile first'
        : isConnected
            ? `Disconnect ${modeName} (${currentProfile?.name || 'Active'})`
            : connectionState === 'connecting'
                ? 'Cancel connection'
                : `Connect via ${modeName} (${currentProfile?.name || 'Selected'})`

    return (
        <div className="sidebar-connect">
            <ConnectionModeSwitcher compact />
            <button
                type="button"
                className={`sidebar-connect-card ${stateClass}`}
                onClick={handleToggle}
                disabled={isDisabled}
                aria-pressed={isConnected || connectionState === 'connecting'}
                aria-describedby={descId}
                title={actionTooltip}
            >
                <span className={`sidebar-power-orb ${stateClass}`} aria-hidden="true">
                    <Power size={22} strokeWidth={2} aria-hidden="true" />
                </span>
                <span className={`sidebar-connect-state ${stateClass}`}>
                    <span className="sidebar-connect-dot" aria-hidden="true" />
                    <span className="sidebar-connect-label">{statusLabel}</span>
                </span>
                <span
                    id={descId}
                    className="sidebar-connect-profile"
                    title={currentProfile ? `${currentProfile.name} (${currentProfile.serverAddress})` : 'No profile selected'}
                >
                    {currentCc && (
                        <span className="sidebar-connect-flag" aria-hidden="true">
                            {getFlag(currentCc, 16)}
                        </span>
                    )}
                    <span className="sidebar-connect-profile-text">{profileSubtitle}</span>
                </span>
            </button>
        </div>
    )
}
