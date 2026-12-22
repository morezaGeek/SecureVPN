import { CheckCircle2, Download, RefreshCw } from 'lucide-react'
import { useUpdates } from '../context/UpdateContext'
import { useVpn } from '../context/VpnContext'
import type { CoreId, CoreStatusInfo } from '../types/electron'

function formatSizeMb(bytes: number | null | undefined): string {
    if (!bytes || bytes <= 0) return ''
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
}

function phaseText(phase: string, percent: number): string {
    switch (phase) {
        case 'downloading':
            return `Downloading ${percent}%`
        case 'verifying':
            return 'Verifying SHA-256…'
        case 'extracting':
            return 'Extracting…'
        case 'installing':
            return 'Installing…'
        default:
            return 'Updating…'
    }
}

export default function CoreUpdatesPanel() {
    const { connectionState } = useVpn()
    const {
        coreVersions,
        coreReport,
        coreChecking,
        coreChecked,
        coreInstalling,
        corePhase,
        corePercent,
        coreError,
        coreNotice,
        coreUpdatesAvailableCount,
        checkCoreUpdates,
        installCoreUpdate
    } = useUpdates()

    const busy = coreInstalling !== null
    const isConnected = connectionState === 'connected' || connectionState === 'connecting'

    const rows: Array<{ id: CoreId; name: string; fallbackVersion: string; status: CoreStatusInfo | null }> = [
        {
            id: 'singbox',
            name: 'sing-box',
            fallbackVersion: '1.14.10-lx.60',
            status: coreReport?.singbox ?? null
        },
        {
            id: 'xray',
            name: 'Xray-core',
            fallbackVersion: '26.12.22',
            status: coreReport?.xray ?? null
        }
    ]

    return (
        <div className="core-updates-card" aria-label="Core Updates">
            <div className="core-updates-header">
                <div className="settings-label">
                    <span className="settings-label-text">Core Updates</span>
                    <span className="settings-label-description">
                        Update sing-box and Xray-core directly from GitHub without updating Secure VPN.
                    </span>
                </div>
                <button
                    type="button"
                    className="btn btn-secondary btn-sm core-check-btn"
                    disabled={coreChecking || busy}
                    onClick={() => { void checkCoreUpdates(false) }}
                >
                    <RefreshCw size={14} className={coreChecking ? 'spin-icon' : ''} />
                    <span>{coreChecking ? 'Checking…' : 'Check Core Updates'}</span>
                </button>
            </div>

            <div className="core-updates-list">
                {rows.map(row => {
                    const installedVersion = row.status?.currentVersion || coreVersions[row.id] || row.fallbackVersion
                    const isThisInstalling = coreInstalling === row.id
                    const hasUpdate = Boolean(row.status?.updateAvailable && row.status?.latestVersion)
                    const sizeLabel = formatSizeMb(row.status?.assetSize)

                    return (
                        <div className="core-update-row" key={row.id}>
                            <div className="core-update-meta">
                                <span className="core-update-name">{row.name}</span>
                                <span className="core-version-pill">{installedVersion}</span>
                            </div>

                            <div className="core-update-action">
                                {isThisInstalling ? (
                                    <div className="core-progress-box" role="status" aria-live="polite">
                                        <span className="core-progress-label">{phaseText(corePhase, corePercent)}</span>
                                        <div className="core-progress-track">
                                            <div
                                                className="core-progress-fill"
                                                style={{
                                                    width: `${corePhase === 'downloading' ? corePercent : 100}%`
                                                }}
                                            />
                                        </div>
                                    </div>
                                ) : hasUpdate ? (
                                    <button
                                        type="button"
                                        className="btn btn-primary btn-sm core-install-btn"
                                        disabled={busy || coreChecking}
                                        onClick={() => { void installCoreUpdate(row.id) }}
                                        title={`Download and install ${row.name} ${row.status!.latestVersion}${sizeLabel ? ` (${sizeLabel})` : ''}`}
                                    >
                                        <Download size={14} />
                                        <span>Update to {row.status!.latestVersion}</span>
                                    </button>
                                ) : row.status?.error ? (
                                    <span className="update-error" title={row.status.error}>Check failed</span>
                                ) : coreChecked ? (
                                    <span className="core-up-to-date">
                                        <CheckCircle2 size={14} />
                                        <span>Up to date</span>
                                    </span>
                                ) : (
                                    <span className="update-message">Not checked</span>
                                )}
                            </div>
                        </div>
                    )
                })}
            </div>

            {isConnected && coreUpdatesAvailableCount > 0 && !busy && (
                <p className="update-message core-update-hint">
                    Downloads while connected; VPN will briefly disconnect when installing the new core.
                </p>
            )}
            {coreNotice && <p className="core-update-notice" role="status">{coreNotice}</p>}
            {coreError && <p className="update-error core-update-error" role="alert">{coreError}</p>}
        </div>
    )
}
