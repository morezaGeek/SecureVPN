import { useEffect } from 'react'
import { History, Sparkles, Wrench, Zap, Cpu } from 'lucide-react'
import { CHANGELOG_ENTRIES, type ChangelogTag } from '../data/changelog'
import { useLanguage } from '../context/LanguageContext'
import packageJson from '../../package.json'

export const CHANGELOG_SEEN_STORAGE_KEY = 'vpn-changelog-seen'

function tagMeta(tag: ChangelogTag, isFa: boolean) {
    switch (tag) {
        case 'new':
            return {
                label: isFa ? 'جدید' : 'NEW',
                color: '#38bdf8',
                bg: 'rgba(56, 189, 248, 0.14)',
                border: 'rgba(56, 189, 248, 0.35)',
                Icon: Sparkles
            }
        case 'improved':
            return {
                label: isFa ? 'بهبود' : 'IMPROVED',
                color: '#34d399',
                bg: 'rgba(16, 185, 129, 0.14)',
                border: 'rgba(16, 185, 129, 0.35)',
                Icon: Zap
            }
        case 'fixed':
            return {
                label: isFa ? 'رفع باگ' : 'FIXED',
                color: '#fbbf24',
                bg: 'rgba(245, 158, 11, 0.14)',
                border: 'rgba(245, 158, 11, 0.35)',
                Icon: Wrench
            }
        case 'cores':
            return {
                label: isFa ? 'هسته و GEO' : 'CORES & GEO',
                color: '#a78bfa',
                bg: 'rgba(139, 92, 246, 0.14)',
                border: 'rgba(139, 92, 246, 0.35)',
                Icon: Cpu
            }
    }
}

export default function ChangelogScreen({ onViewed }: { onViewed?: () => void }) {
    const { language, t } = useLanguage()
    const isFa = language === 'fa'

    useEffect(() => {
        localStorage.setItem(CHANGELOG_SEEN_STORAGE_KEY, packageJson.version)
        onViewed?.()
    }, [onViewed])

    return (
        <div className="settings-screen" style={{ display: 'flex', flexDirection: 'column', gap: 'var(--spacing-md)' }}>
            <div className="card-header" style={{ marginBottom: 0 }}>
                <div style={{ display: 'flex', alignItems: 'center', gap: '10px' }}>
                    <History size={22} style={{ color: 'var(--accent-blue)' }} aria-hidden="true" />
                    <h2 className="card-title" style={{ margin: 0 }}>{t('changelog.title')}</h2>
                    <span
                        style={{
                            fontSize: '0.74rem',
                            fontWeight: 700,
                            padding: '2px 9px',
                            borderRadius: '999px',
                            background: 'rgba(59, 130, 246, 0.16)',
                            color: '#60a5fa',
                            border: '1px solid rgba(59, 130, 246, 0.35)',
                            fontFamily: 'monospace'
                        }}
                    >
                        v{packageJson.version}
                    </span>
                </div>
            </div>

            <p style={{ margin: 0, fontSize: '0.82rem', color: 'var(--text-secondary)', lineHeight: 1.5 }}>
                {t('changelog.subtitle')}
            </p>

            <div style={{ display: 'flex', flexDirection: 'column', gap: '12px' }}>
                {CHANGELOG_ENTRIES.map(entry => {
                    const isCurrent = entry.version === packageJson.version
                    return (
                        <article
                            key={entry.version}
                            style={{
                                background: 'var(--bg-card)',
                                border: isCurrent
                                    ? '1px solid rgba(56, 189, 248, 0.42)'
                                    : '1px solid var(--border-color)',
                                borderRadius: '12px',
                                padding: '16px 18px',
                                display: 'flex',
                                flexDirection: 'column',
                                gap: '12px'
                            }}
                        >
                            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: '10px', flexWrap: 'wrap' }}>
                                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap' }}>
                                    <span
                                        style={{
                                            fontFamily: 'monospace',
                                            fontWeight: 700,
                                            fontSize: '0.92rem',
                                            color: isCurrent ? '#38bdf8' : 'var(--text-primary)'
                                        }}
                                    >
                                        v{entry.version}
                                    </span>
                                    {isCurrent && (
                                        <span
                                            style={{
                                                fontSize: '0.68rem',
                                                fontWeight: 700,
                                                padding: '2px 8px',
                                                borderRadius: '999px',
                                                background: 'rgba(16, 185, 129, 0.16)',
                                                color: 'var(--accent-green)',
                                                border: '1px solid rgba(16, 185, 129, 0.38)'
                                            }}
                                        >
                                            {isFa ? 'نسخه فعلی' : 'INSTALLED'}
                                        </span>
                                    )}
                                    <strong style={{ fontSize: '0.9rem', color: 'var(--text-primary)' }}>
                                        {isFa ? entry.titleFa : entry.titleEn}
                                    </strong>
                                </div>
                                <time
                                    dateTime={entry.date}
                                    style={{ fontSize: '0.75rem', color: 'var(--text-secondary)', fontFamily: 'monospace' }}
                                >
                                    {entry.date}
                                </time>
                            </div>

                            <ul style={{ listStyle: 'none', margin: 0, padding: 0, display: 'flex', flexDirection: 'column', gap: '8px' }}>
                                {entry.items.map((item, idx) => {
                                    const meta = tagMeta(item.tag, isFa)
                                    const Icon = meta.Icon
                                    return (
                                        <li
                                            key={idx}
                                            style={{
                                                display: 'flex',
                                                alignItems: 'flex-start',
                                                gap: '10px',
                                                fontSize: '0.82rem',
                                                lineHeight: 1.55,
                                                color: 'var(--text-primary)'
                                            }}
                                        >
                                            <span
                                                style={{
                                                    display: 'inline-flex',
                                                    alignItems: 'center',
                                                    gap: '4px',
                                                    flexShrink: 0,
                                                    marginTop: '2px',
                                                    fontSize: '0.66rem',
                                                    fontWeight: 700,
                                                    letterSpacing: '0.03em',
                                                    padding: '2px 7px',
                                                    borderRadius: '6px',
                                                    color: meta.color,
                                                    background: meta.bg,
                                                    border: `1px solid ${meta.border}`
                                                }}
                                            >
                                                <Icon size={11} aria-hidden="true" />
                                                {meta.label}
                                            </span>
                                            <span>{isFa ? item.fa : item.en}</span>
                                        </li>
                                    )
                                })}
                            </ul>
                        </article>
                    )
                })}
            </div>
        </div>
    )
}
