import { useCallback, useEffect, useMemo, useState } from 'react'
import { BarChart3, Trash2, RefreshCw, ArrowDown, ArrowUp, Activity } from 'lucide-react'
import { formatBytes } from '../types'
import { useLanguage } from '../context/LanguageContext'

interface DayEntry {
    date: string
    rx: number
    tx: number
    sessions: number
    durationSec: number
}

interface UsageReport {
    days: DayEntry[]
    totals: {
        todayRx: number
        todayTx: number
        weekRx: number
        weekTx: number
        monthRx: number
        monthTx: number
        allRx: number
        allTx: number
        allSessions: number
        allDurationSec: number
    }
}

const EMPTY_REPORT: UsageReport = {
    days: [],
    totals: {
        todayRx: 0, todayTx: 0,
        weekRx: 0, weekTx: 0,
        monthRx: 0, monthTx: 0,
        allRx: 0, allTx: 0,
        allSessions: 0, allDurationSec: 0
    }
}

export default function UsageScreen() {
    const { t } = useLanguage()
    const [report, setReport] = useState<UsageReport>(EMPTY_REPORT)
    const [loading, setLoading] = useState(false)

    const load = useCallback(async () => {
        if (!window.electronAPI?.getUsageHistory) return
        setLoading(true)
        try {
            const data = await window.electronAPI.getUsageHistory()
            if (data && data.totals) setReport(data)
        } finally {
            setLoading(false)
        }
    }, [])

    useEffect(() => {
        void load()
    }, [load])

    const handleClear = async () => {
        if (!confirm(t('usage.confirmClear'))) return
        await window.electronAPI?.clearUsageHistory?.()
        setReport(EMPTY_REPORT)
    }

    const recentDays = useMemo(() => {
        const map = new Map(report.days.map(d => [d.date, d]))
        const list: DayEntry[] = []
        const now = new Date()
        for (let i = 13; i >= 0; i--) {
            const dt = new Date(now.getFullYear(), now.getMonth(), now.getDate() - i)
            const key = `${dt.getFullYear()}-${String(dt.getMonth() + 1).padStart(2, '0')}-${String(dt.getDate()).padStart(2, '0')}`
            list.push(map.get(key) || { date: key, rx: 0, tx: 0, sessions: 0, durationSec: 0 })
        }
        return list
    }, [report.days])

    const maxDayBytes = useMemo(
        () => Math.max(1, ...recentDays.map(d => d.rx + d.tx)),
        [recentDays]
    )

    const summaryCards = [
        { label: t('usage.today'), rx: report.totals.todayRx, tx: report.totals.todayTx },
        { label: t('usage.last7Days'), rx: report.totals.weekRx, tx: report.totals.weekTx },
        { label: t('usage.last30Days'), rx: report.totals.monthRx, tx: report.totals.monthTx },
        { label: t('usage.allTime'), rx: report.totals.allRx, tx: report.totals.allTx }
    ]

    return (
        <div>
            <div className="card-header" style={{ marginBottom: 'var(--spacing-lg)' }}>
                <h2 className="card-title" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                    <BarChart3 size={22} aria-hidden="true" />
                    {t('usage.title')}
                </h2>
                <div style={{ display: 'flex', gap: '8px' }}>
                    <button type="button" className="btn btn-secondary" onClick={() => void load()} disabled={loading}>
                        <RefreshCw size={15} className={loading ? 'spin-animation' : ''} aria-hidden="true" />
                        {t('common.refresh')}
                    </button>
                    <button type="button" className="btn btn-secondary" onClick={() => void handleClear()}>
                        <Trash2 size={15} aria-hidden="true" />
                        {t('usage.clear')}
                    </button>
                </div>
            </div>

            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(170px, 1fr))', gap: '12px', marginBottom: 'var(--spacing-xl)' }}>
                {summaryCards.map(card => (
                    <div key={card.label} className="card" style={{ padding: '16px' }}>
                        <div style={{ fontSize: 12, color: 'var(--text-secondary)', marginBottom: '6px', fontWeight: 600 }}>
                            {card.label}
                        </div>
                        <div style={{ fontSize: 22, fontWeight: 700, color: 'var(--text-primary)', marginBottom: '8px' }} dir="ltr">
                            {formatBytes(card.rx + card.tx)}
                        </div>
                        <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12, color: 'var(--text-muted)' }} dir="ltr">
                            <span style={{ display: 'inline-flex', alignItems: 'center', gap: '3px', color: 'var(--accent-primary)' }}>
                                <ArrowDown size={12} aria-hidden="true" /> {formatBytes(card.rx)}
                            </span>
                            <span style={{ display: 'inline-flex', alignItems: 'center', gap: '3px', color: 'var(--accent-green)' }}>
                                <ArrowUp size={12} aria-hidden="true" /> {formatBytes(card.tx)}
                            </span>
                        </div>
                    </div>
                ))}
            </div>

            <div className="card" style={{ padding: '20px', marginBottom: 'var(--spacing-lg)' }}>
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '16px' }}>
                    <h3 style={{ fontSize: '0.95rem', fontWeight: 600, margin: 0 }}>{t('usage.chartTitle')}</h3>
                    <span style={{ fontSize: 12, color: 'var(--text-secondary)', display: 'inline-flex', alignItems: 'center', gap: '6px' }}>
                        <Activity size={14} aria-hidden="true" />
                        {t('usage.sessions')}: {report.totals.allSessions}
                    </span>
                </div>

                <div
                    role="img"
                    aria-label={t('usage.chartTitle')}
                    style={{
                        display: 'grid',
                        gridTemplateColumns: 'repeat(14, 1fr)',
                        alignItems: 'end',
                        gap: '6px',
                        height: '160px',
                        paddingTop: '12px'
                    }}
                    dir="ltr"
                >
                    {recentDays.map(day => {
                        const total = day.rx + day.tx
                        const pct = total > 0 ? Math.max(6, Math.round((total / maxDayBytes) * 100)) : 2
                        const rxPct = total > 0 ? Math.round((day.rx / total) * 100) : 100
                        const shortLabel = day.date.slice(5)
                        return (
                            <div
                                key={day.date}
                                title={`${day.date}: ${formatBytes(total)} (↓ ${formatBytes(day.rx)} / ↑ ${formatBytes(day.tx)}, ${day.sessions} sessions)`}
                                style={{ display: 'flex', flexDirection: 'column', alignItems: 'center', height: '100%', justifyContent: 'flex-end', gap: '6px' }}
                            >
                                <div
                                    style={{
                                        width: '100%',
                                        maxWidth: '28px',
                                        height: `${pct}%`,
                                        borderRadius: '6px 6px 2px 2px',
                                        overflow: 'hidden',
                                        display: 'flex',
                                        flexDirection: 'column',
                                        background: total > 0 ? 'var(--accent-green)' : 'var(--border-color)',
                                        opacity: total > 0 ? 1 : 0.35
                                    }}
                                >
                                    {total > 0 && (
                                        <div style={{ width: '100%', height: `${rxPct}%`, background: 'var(--accent-primary)' }} />
                                    )}
                                </div>
                                <span style={{ fontSize: 10, color: 'var(--text-muted)', fontFamily: 'monospace' }}>
                                    {shortLabel}
                                </span>
                            </div>
                        )
                    })}
                </div>
            </div>
        </div>
    )
}
