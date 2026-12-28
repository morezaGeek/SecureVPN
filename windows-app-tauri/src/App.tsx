import { useState, useEffect } from 'react'
import { VpnProvider, useVpn } from './context/VpnContext'
import { ThemeProvider } from './context/ThemeContext'
import { LanguageProvider, useLanguage } from './context/LanguageContext'
import HomeScreen from './screens/HomeScreen'
import ProfilesScreen from './screens/ProfilesScreen'
import UsageScreen from './screens/UsageScreen'
import HotspotScreen from './screens/HotspotScreen'
import SettingsScreen from './screens/SettingsScreen'
import LogsScreen from './screens/LogsScreen'
import ChangelogScreen, { CHANGELOG_SEEN_STORAGE_KEY } from './screens/ChangelogScreen'
import { Home, User, Settings, FileText, BarChart3, Wifi, History, Minus, Square, X, Shield } from 'lucide-react'
import { UpdateProvider, useUpdates } from './context/UpdateContext'
import UpdateButton from './components/UpdateButton'
import SidebarConnectButton from './components/SidebarConnectButton'
import OpenConnectGroupDialog from './components/OpenConnectGroupDialog'
import ErrorBoundary from './components/ErrorBoundary'
import packageJson from '../package.json'

type Screen = 'home' | 'profiles' | 'usage' | 'hotspot' | 'settings' | 'logs' | 'changelog'

function HotspotNavBadge() {
    const { hotspotStatus } = useVpn()
    if (hotspotStatus.state !== 'running' && hotspotStatus.state !== 'starting') return null
    return (
        <span
            style={{
                marginInlineStart: 'auto',
                display: 'inline-flex',
                alignItems: 'center',
                gap: '4px',
                fontSize: '0.68rem',
                fontWeight: 700,
                padding: '1px 6px',
                borderRadius: '999px',
                background: hotspotStatus.state === 'running' ? 'rgba(16, 185, 129, 0.2)' : 'rgba(245, 158, 11, 0.2)',
                color: hotspotStatus.state === 'running' ? 'var(--accent-green)' : '#fbbf24'
            }}
            aria-label={hotspotStatus.state === 'running' ? `Hotspot active with ${hotspotStatus.clients} devices` : 'Hotspot starting'}
        >
            <span
                style={{
                    width: '6px',
                    height: '6px',
                    borderRadius: '50%',
                    background: hotspotStatus.state === 'running' ? 'var(--accent-green)' : '#fbbf24'
                }}
                aria-hidden="true"
            />
            {hotspotStatus.state === 'running' ? hotspotStatus.clients : '…'}
        </span>
    )
}

function SettingsNavBadge() {
    const { coreUpdatesAvailableCount } = useUpdates()
    if (coreUpdatesAvailableCount <= 0) return null
    return <span className="update-dot" aria-label="Core update available" title="Core update available" />
}

function AppShell() {
    const { t } = useLanguage()
    const [currentScreen, setCurrentScreen] = useState<Screen>(() => {
        const saved = localStorage.getItem('vpn-last-screen')
        return ['home', 'profiles', 'usage', 'hotspot', 'settings', 'logs', 'changelog'].includes(saved || '') ? saved as Screen : 'home'
    })
    const [hasUnseenChangelog, setHasUnseenChangelog] = useState<boolean>(() => {
        return localStorage.getItem(CHANGELOG_SEEN_STORAGE_KEY) !== packageJson.version
    })

    useEffect(() => { localStorage.setItem('vpn-last-screen', currentScreen) }, [currentScreen])

    useEffect(() => {
        window.dispatchEvent(new Event('app-ready'))
    }, [])

    const handleMinimize = () => window.electronAPI?.minimize()
    const handleMaximize = () => window.electronAPI?.maximize()
    const handleClose = () => window.electronAPI?.close()

    return (
        <div className="app-container">
            {/* Title Bar */}
            <div className="title-bar" data-tauri-drag-region>
                <Shield className="title-bar-icon" size={16} />
                <span className="title-bar-title" data-tauri-drag-region>Secure VPN</span>
                <div className="title-bar-buttons">
                    <button className="title-bar-button" onClick={handleMinimize} title="Minimize">
                        <Minus size={16} />
                    </button>
                    <button className="title-bar-button" onClick={handleMaximize} title="Maximize">
                        <Square size={14} />
                    </button>
                    <button className="title-bar-button close" onClick={handleClose} title="Close">
                        <X size={16} />
                    </button>
                </div>
            </div>

            {/* Main Layout */}
            <div className="main-layout">
                {/* Sidebar */}
                <nav className="sidebar" aria-label="Primary">
                    <div className="sidebar-nav">
                        <button
                            className={`nav-item ${currentScreen === 'home' ? 'active' : ''}`}
                            onClick={() => setCurrentScreen('home')}
                        >
                            <Home size={20} />
                            <span>{t('nav.connection')}</span>
                        </button>
                        <button
                            className={`nav-item ${currentScreen === 'profiles' ? 'active' : ''}`}
                            onClick={() => setCurrentScreen('profiles')}
                        >
                            <User size={20} />
                            <span>{t('nav.profiles')}</span>
                        </button>
                        <button
                            className={`nav-item ${currentScreen === 'usage' ? 'active' : ''}`}
                            onClick={() => setCurrentScreen('usage')}
                        >
                            <BarChart3 size={20} />
                            <span>{t('nav.usage')}</span>
                        </button>
                        <button
                            className={`nav-item ${currentScreen === 'hotspot' ? 'active' : ''}`}
                            onClick={() => setCurrentScreen('hotspot')}
                        >
                            <Wifi size={20} />
                            <span>{t('nav.hotspot')}</span>
                            <HotspotNavBadge />
                        </button>
                        <button
                            className={`nav-item ${currentScreen === 'settings' ? 'active' : ''}`}
                            onClick={() => setCurrentScreen('settings')}
                        >
                            <Settings size={20} />
                            <span>{t('nav.settings')}</span>
                            <SettingsNavBadge />
                        </button>
                        <button
                            className={`nav-item ${currentScreen === 'logs' ? 'active' : ''}`}
                            onClick={() => setCurrentScreen('logs')}
                        >
                            <FileText size={20} />
                            <span>{t('nav.logs')}</span>
                        </button>
                        <button
                            className={`nav-item ${currentScreen === 'changelog' ? 'active' : ''}`}
                            onClick={() => setCurrentScreen('changelog')}
                        >
                            <History size={20} />
                            <span>{t('nav.changelog')}</span>
                            {hasUnseenChangelog && (
                                <span className="update-dot" aria-label="New release notes" title="What's new in this version" />
                            )}
                        </button>
                    </div>

                    <SidebarConnectButton />

                    <div className="sidebar-footer" style={{ display: 'flex', flexDirection: 'column', alignItems: 'flex-start', gap: '4px', padding: '0 4px' }}>
                        <span className="version-text" style={{ fontSize: '0.8rem' }}>
                            v{packageJson.version}
                        </span>
                        <UpdateButton compact />
                    </div>
                </nav>

                {/* Content */}
                <main className={`main-content${currentScreen === 'profiles' ? ' profiles-content' : ''}`}>
                    {currentScreen === 'home' && <HomeScreen />}
                    {currentScreen === 'profiles' && <ProfilesScreen />}
                    {currentScreen === 'usage' && <UsageScreen />}
                    {currentScreen === 'hotspot' && <HotspotScreen />}
                    {currentScreen === 'settings' && <SettingsScreen />}
                    {currentScreen === 'logs' && <LogsScreen />}
                    {currentScreen === 'changelog' && (
                        <ChangelogScreen onViewed={() => setHasUnseenChangelog(false)} />
                    )}
                </main>
            </div>
        </div>
    )
}

function App() {
    return (
        <ErrorBoundary>
            <LanguageProvider>
                <ThemeProvider>
                    <VpnProvider>
                        <UpdateProvider>
                            <AppShell />
                            <OpenConnectGroupDialog />
                        </UpdateProvider>
                    </VpnProvider>
                </ThemeProvider>
            </LanguageProvider>
        </ErrorBoundary>
    )
}

export default App
