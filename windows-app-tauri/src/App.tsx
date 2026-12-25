import { useState, useEffect } from 'react'
import { VpnProvider } from './context/VpnContext'
import { ThemeProvider } from './context/ThemeContext'
import { LanguageProvider, useLanguage } from './context/LanguageContext'
import HomeScreen from './screens/HomeScreen'
import ProfilesScreen from './screens/ProfilesScreen'
import UsageScreen from './screens/UsageScreen'
import SettingsScreen from './screens/SettingsScreen'
import LogsScreen from './screens/LogsScreen'
import { Home, User, Settings, FileText, BarChart3, Minus, Square, X, Shield } from 'lucide-react'
import { UpdateProvider, useUpdates } from './context/UpdateContext'
import UpdateButton from './components/UpdateButton'
import SidebarConnectButton from './components/SidebarConnectButton'
import OpenConnectGroupDialog from './components/OpenConnectGroupDialog'
import packageJson from '../package.json'

type Screen = 'home' | 'profiles' | 'usage' | 'settings' | 'logs'

function SettingsNavBadge() {
    const { coreUpdatesAvailableCount } = useUpdates()
    if (coreUpdatesAvailableCount <= 0) return null
    return <span className="update-dot" aria-label="Core update available" title="Core update available" />
}

function AppShell() {
    const { t } = useLanguage()
    const [currentScreen, setCurrentScreen] = useState<Screen>(() => {
        const saved = localStorage.getItem('vpn-last-screen')
        return ['home', 'profiles', 'usage', 'settings', 'logs'].includes(saved || '') ? saved as Screen : 'home'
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
                    {currentScreen === 'settings' && <SettingsScreen />}
                    {currentScreen === 'logs' && <LogsScreen />}
                </main>
            </div>
        </div>
    )
}

function App() {
    return (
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
    )
}

export default App
