import { Download, RefreshCw } from 'lucide-react'
import { useUpdates } from '../context/UpdateContext'

export default function UpdateButton({ compact = false }: { compact?: boolean }) {
    const { available, checking, checked, phase, percent, error, check, install } = useUpdates()
    const busy = phase !== 'idle'
    const label = phase === 'downloading'
        ? (compact ? `${percent}%` : `Downloading ${percent}%`)
        : phase === 'installing'
            ? (compact ? 'Updating…' : 'Installing & restarting…')
            : checking
                ? 'Checking…'
                : available
                    ? (compact ? `Update v${available.version}` : `Update to v${available.version}`)
                    : 'Check for Updates'
    const compactErrorLabel = !error ? '' : !available ? 'Check failed'
        : /already open/i.test(error) ? 'Setup already open'
        : /cancel|uac/i.test(error) ? 'Install cancelled'
        : 'Update failed; retry'
    return <div className={compact ? 'update-footer-control' : 'update-settings-control'}>
        <button
            className={compact ? `update-sidebar-button ${available ? 'available' : ''}` : 'btn btn-secondary'}
            disabled={busy || checking}
            onClick={() => {
                if (available) void install()
                else void check()
            }}
            title={available ? `Download, verify SHA-256, and update silently to v${available.version} inside the app (auto-restarts; settings are kept).` : 'Check GitHub for a newer Windows version'}
        >
            {available && !busy && !checking ? <Download size={compact ? 14 : 16} /> : <RefreshCw size={compact ? 14 : 16} className={busy || checking ? 'spin-animation' : ''} />}
            <span>{label}</span>
            {available && !busy && <span className="update-dot" aria-label="Update available" />}
        </button>
        {error && <span className="update-error" role="alert" title={error}>{compact ? compactErrorLabel : error}</span>}
        {checked && !available && !error && !checking && <span className="update-message" role="status">{compact ? 'Up to date' : 'You have the latest Windows version.'}</span>}
        {!compact && available && <span className="update-message">Updates automatically in the background with no installer wizard and restarts into v{available.version}. All profiles and settings are kept.</span>}
    </div>
}
