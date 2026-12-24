import { CheckCircle2, Database, Download, RefreshCw } from 'lucide-react'
import { useUpdates } from '../context/UpdateContext'
import { useVpn } from '../context/VpnContext'

function formatUpdatedDate(iso?: string | null): string {
    if (!iso) return ''
    const match = iso.match(/^(\d{4}-\d{2}-\d{2})/)
    return match ? match[1] : iso
}

export default function IranRulesPanel() {
    const { connectionState } = useVpn()
    const {
        rulesReport,
        rulesChecking,
        rulesChecked,
        rulesInstalling,
        rulesProgress,
        rulesError,
        rulesNotice,
        checkRulesUpdates,
        installRulesUpdate
    } = useUpdates()

    const isConnected = connectionState === 'connected' || connectionState === 'connecting'
    const currentVersion = rulesReport?.currentVersion || '202612231152'
    const dateText = formatUpdatedDate(rulesReport?.currentUpdatedAt)
    const hasUpdate = Boolean(rulesReport?.updateAvailable && rulesReport?.latestVersion)
    const rulesCount = rulesReport?.rulesCount || 12

    const progressPct = rulesProgress
        ? rulesProgress.phase === 'downloading' && rulesProgress.total > 0
            ? Math.min(100, Math.round((rulesProgress.completed / rulesProgress.total) * 100))
            : 100
        : 0

    const progressLabel = rulesProgress
        ? rulesProgress.phase === 'downloading'
            ? `Downloading ${rulesProgress.completed}/${rulesProgress.total}`
            : rulesProgress.phase === 'verifying'
                ? 'Validating with sing-box…'
                : 'Installing…'
        : ''

    return (
        <div className="core-updates-card" aria-label="Iran Routing Rules" style={{ marginTop: 'var(--spacing-md)' }}>
            <div className="core-updates-header">
                <div className="settings-label">
                    <span className="settings-label-text" style={{ display: 'flex', alignItems: 'center', gap: '6px' }}>
                        <Database size={15} aria-hidden="true" />
                        <span>Iran Routing Rules</span>
                    </span>
                    <span className="settings-label-description">
                        Government, banking &amp; payment sites go direct; other .ir &amp; domestic sites route by verified Iranian IP so foreign-hosted .ir domains stay on VPN.
                    </span>
                </div>
                <button
                    type="button"
                    className="btn btn-secondary btn-sm core-check-btn"
                    disabled={rulesChecking || rulesInstalling}
                    onClick={() => { void checkRulesUpdates(false) }}
                >
                    <RefreshCw size={14} className={rulesChecking ? 'spin-icon' : ''} />
                    <span>{rulesChecking ? 'Checking…' : 'Check Rules'}</span>
                </button>
            </div>

            <div className="core-updates-list">
                <div className="core-update-row">
                    <div className="core-update-meta" style={{ flexWrap: 'wrap' }}>
                        <span className="core-update-name">GeoIP + Gov/Bank/Pay</span>
                        <span className="core-version-pill">{currentVersion}</span>
                        <span className="update-message" style={{ fontSize: 11.5 }}>
                            {rulesCount} binary rule-sets{dateText ? ` · ${dateText}` : ''}
                        </span>
                    </div>

                    <div className="core-update-action">
                        {rulesInstalling ? (
                            <div className="core-progress-box" role="status" aria-live="polite">
                                <span className="core-progress-label">{progressLabel}</span>
                                <div className="core-progress-track">
                                    <div className="core-progress-fill" style={{ width: `${progressPct}%` }} />
                                </div>
                            </div>
                        ) : hasUpdate ? (
                            <button
                                type="button"
                                className="btn btn-primary btn-sm core-install-btn"
                                disabled={rulesChecking}
                                onClick={() => { void installRulesUpdate() }}
                            >
                                <Download size={14} />
                                <span>Update to {rulesReport!.latestVersion}</span>
                            </button>
                        ) : (
                            <div style={{ display: 'inline-flex', alignItems: 'center', gap: '8px' }}>
                                {rulesChecked && !rulesReport?.error && (
                                    <span className="core-up-to-date">
                                        <CheckCircle2 size={14} />
                                        <span>Up to date</span>
                                    </span>
                                )}
                                <button
                                    type="button"
                                    className="btn btn-secondary btn-sm"
                                    disabled={rulesChecking || rulesInstalling}
                                    onClick={() => { void installRulesUpdate() }}
                                    title="Download the latest Iran IP, CDN, government, bank, and payment rule-sets"
                                >
                                    <Download size={13} />
                                    <span>Update Rules</span>
                                </button>
                            </div>
                        )}
                    </div>
                </div>
            </div>

            {isConnected && hasUpdate && !rulesInstalling && (
                <p className="update-message core-update-hint">
                    New rules download without disconnecting; reconnect VPN afterward to apply.
                </p>
            )}
            {rulesNotice && <p className="core-update-notice" role="status">{rulesNotice}</p>}
            {rulesError && <p className="update-error core-update-error" role="alert">{rulesError}</p>}
        </div>
    )
}
