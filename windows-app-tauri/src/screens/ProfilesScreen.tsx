import { useState, useEffect, useMemo, useRef } from 'react'
import { useVpn } from '../context/VpnContext'
import { VpnProfile, VpnProtocol, AuthType, PROTOCOL_INFO, createDefaultProfile, SingboxTransport, SingboxSecurity,
    XHTTP_MODES, effectiveXhttpMode, linkXhttpMode } from '../types'
import { Plus, Globe, Edit2, Trash2, X, Check, Download, Upload, Clipboard, RefreshCw, Link as LinkIcon, Database, Play, RotateCcw, Share2, ArrowDownWideNarrow, QrCode, Image as ImageIcon } from 'lucide-react'
import { parseImportPayload, parseOvpnConfig, generateShareLink } from '../utils/linkParser'
import { orderProfilesBySubscription, sortProfilesByPing, type ProfileSort } from '../utils/profilePresentation'
import ProfileListCard from '../components/ProfileListCard'
import QrModal from '../components/QrModal'
import { useLanguage } from '../context/LanguageContext'

export default function ProfilesScreen() {
    const { 
        profiles, 
        currentProfile, 
        addProfile, 
        updateProfile, 
        deleteProfile, 
        selectProfile, 
        subscriptions, 
        addSubscription, 
        updateSubscription,
        deleteSubscription, 
        refreshSubscription, 
        refreshingSubIds,
        testAllPings, 
        testSingleProfile,
        clearPings,
        cancelPings,
        pingProgress,
        isTestingPings,
        testingProfileIds,
        settings
    } = useVpn()
    const { t } = useLanguage()
    const [qrModal, setQrModal] = useState<{ title: string; value: string } | null>(null)
    const qrFileInputRef = useRef<HTMLInputElement>(null)
    const [pingMode, setPingMode] = useState<'tcp' | 'http' | 'real'>(() => {
        const saved = localStorage.getItem('vpn-ping-mode')
        if (saved === 'real' || saved === 'tcp') return saved
        return 'real'
    })

    useEffect(() => {
        localStorage.setItem('vpn-ping-mode', pingMode)
    }, [pingMode])

    const [isModalOpen, setIsModalOpen] = useState(false)
    const [editingProfile, setEditingProfile] = useState<VpnProfile | null>(null)
    const [formData, setFormData] = useState<VpnProfile>(createDefaultProfile())
    const [isSubModalOpen, setIsSubModalOpen] = useState(false)
    const [subFormData, setSubFormData] = useState({ id: '', name: '', url: '' })
    const [isAddingSub, setIsAddingSub] = useState(false)
    const [selectedSubId, setSelectedSubId] = useState<string | null>(() => {
        const saved = localStorage.getItem('vpn-selected-subscription')
        try {
            const cached = JSON.parse(localStorage.getItem('vpn-subscriptions') || '[]')
            return cached.some((sub: { id: string }) => sub.id === saved) ? saved : null
        } catch { return null }
    })
    useEffect(() => {
        if (selectedSubId) localStorage.setItem('vpn-selected-subscription', selectedSubId)
        else localStorage.removeItem('vpn-selected-subscription')
    }, [selectedSubId])
    const [editingSub, setEditingSub] = useState<boolean>(false)
    const [profileSort, setProfileSort] = useState<ProfileSort>(() =>
        localStorage.getItem('vpn-profile-sort') === 'ping' ? 'ping' : 'default')
    const [actionTarget, setActionTarget] = useState<{ id: string; keyboard: boolean } | null>(null)
    const [shareStatus, setShareStatus] = useState<{ profileId: string; message: string } | null>(null)
    const actionsTrigger = useRef<HTMLButtonElement | null>(null)
    const editAction = useRef<HTMLButtonElement>(null)
    const sortControl = useRef<HTMLSelectElement>(null)
    const pingingIds = useMemo(() => new Set(testingProfileIds), [testingProfileIds])
    const visibleProfiles = useMemo(() => selectedSubId
        ? profiles.filter(p => p.subscriptionId === selectedSubId)
        : orderProfilesBySubscription(profiles, subscriptions), [profiles, subscriptions, selectedSubId])
    const displayedProfiles = useMemo(() => profileSort === 'ping' ? sortProfilesByPing(visibleProfiles)
        : visibleProfiles, [profileSort, visibleProfiles])
    const actionProfile = displayedProfiles.find(profile => profile.id === actionTarget?.id)

    useEffect(() => {
        localStorage.setItem('vpn-profile-sort', profileSort)
    }, [profileSort])

    useEffect(() => {
        if (!actionTarget) return
        if (!actionProfile) {
            setActionTarget(null)
            setShareStatus(null)
            actionsTrigger.current = null
            return
        }
        actionsTrigger.current?.scrollIntoView({ block: 'nearest' })
        if (actionTarget.keyboard) editAction.current?.focus({ preventScroll: true })
    }, [actionTarget, actionProfile?.id])

    const closeActions = (restoreFocus = false) => {
        setActionTarget(null)
        setShareStatus(null)
        if (restoreFocus) actionsTrigger.current?.focus({ preventScroll: true })
        actionsTrigger.current = null
    }

    const showActions = (id: string, trigger: HTMLButtonElement, keyboard: boolean) => {
        actionsTrigger.current = trigger
        setShareStatus(null)
        setActionTarget({ id, keyboard })
    }

    const chooseSubscription = (id: string | null) => {
        closeActions()
        setSelectedSubId(id)
    }

    const openAddModal = () => {
        setEditingProfile(null)
        setFormData(createDefaultProfile())
        setIsModalOpen(true)
    }

    const openEditModal = (profile: VpnProfile) => {
        setEditingProfile(profile)
        setFormData({ ...profile })
        setIsModalOpen(true)
    }

    const handleSave = () => {
        if (!formData.name.trim() || !formData.serverAddress.trim()) {
            return // Basic validation
        }

        if (editingProfile) {
            updateProfile(formData)
        } else {
            addProfile(formData)
        }
        setIsModalOpen(false)
    }

    const handleDelete = (profile: VpnProfile) => {
        if (confirm(`Delete “${profile.name}”?`)) {
            deleteProfile(profile.id)
            closeActions()
            sortControl.current?.focus({ preventScroll: true })
        }
    }

    const handleChange = (field: keyof VpnProfile, value: any) => {
        setFormData(prev => ({ ...prev, [field]: value }))
    }

    // Export profiles to JSON file
    const handleExport = async (items: VpnProfile[] = profiles) => {
        const api = window.electronAPI
        if (!api) return
        if (items.length === 0) {
            alert('No profiles to export')
            return
        }

        try {
            const result = await api.showSaveDialog({
                title: 'Export Profiles',
                defaultPath: 'vpn-profiles.json',
                filters: [{ name: 'JSON Files', extensions: ['json'] }]
            })

            if (!result.canceled && result.filePath) {
                // Remove sensitive data or keep it based on user choice
                const exportData = {
                    version: '1.0',
                    exportedAt: new Date().toISOString(),
                    profiles: items.map(p => ({
                        ...p,
                        password: '' // Don't export passwords for security
                    }))
                }

                const writeResult = await api.writeFile(
                    result.filePath,
                    JSON.stringify(exportData, null, 2)
                )

                if (writeResult.success) {
                    alert(`Exported ${items.length} profile(s) successfully!`)
                } else {
                    alert('Failed to export: ' + writeResult.error)
                }
            }
        } catch (error) {
            console.error('Export error:', error)
            alert('Failed to export profiles')
        }
    }

    const buildShareableUri = (profile: VpnProfile): string => {
        if (profile.protocol === 'ikev2' && profile.serverAddress) {
            const params = new URLSearchParams()
            const auth = profile.ikev2AuthType === 'psk' ? 'psk' : 'eap'
            params.set('auth', auth)
            if (profile.ikev2RemoteId) params.set('remoteId', profile.ikev2RemoteId)
            const host = profile.serverAddress.includes(':') && !profile.serverAddress.startsWith('[')
                ? `[${profile.serverAddress}]` : profile.serverAddress
            const userInfo = auth === 'psk'
                ? encodeURIComponent(profile.password || '')
                : `${encodeURIComponent(profile.username || '')}:${encodeURIComponent(profile.password || '')}`
            return `ikev2://${userInfo}@${host}:${profile.port || 500}?${params.toString()}#${encodeURIComponent(profile.name)}`
        }
        const canShare = profile.protocol !== 'openconnect' && (
            Boolean(profile.singboxConfig?.uuid) ||
            (profile.protocol === 'wireguard' && Boolean(profile.singboxConfig?.wgPrivateKey && profile.singboxConfig?.wgPublicKey))
        )
        if (canShare && profile.singboxConfig) {
            try {
                return generateShareLink(profile.protocol, profile.name, {
                    ...profile.singboxConfig,
                    address: profile.serverAddress,
                    port: profile.port,
                })
            } catch { /* fallback below */ }
        }
        return ''
    }

    const shareProfile = async (profile: VpnProfile) => {
        const link = buildShareableUri(profile)
        if (!link) {
            await handleExport([profile])
            return
        }
        try {
            await navigator.clipboard.writeText(link)
            setShareStatus({ profileId: profile.id, message: 'Link copied. It includes the profile credentials.' })
        } catch {
            setShareStatus({ profileId: profile.id, message: 'Could not copy the profile link. Try again.' })
        }
    }

    const openQrForProfile = (profile: VpnProfile) => {
        const link = buildShareableUri(profile)
        if (!link) {
            setShareStatus({ profileId: profile.id, message: 'QR export is only available for URI-based profiles.' })
            return
        }
        setQrModal({ title: profile.name, value: link })
    }

    const handleScanQrImageFile = async (file: File) => {
        try {
            const Detector = (window as any).BarcodeDetector
            if (!Detector) {
                alert('Local QR image decoding is not supported by this WebView2 runtime. Please use Paste Link or Import file.')
                return
            }
            const detector = new Detector({ formats: ['qr_code'] })
            const bitmap = await createImageBitmap(file)
            const codes = await detector.detect(bitmap)
            bitmap.close?.()
            const raw = codes?.[0]?.rawValue?.trim()
            if (!raw) {
                alert('No QR code was detected in the selected image.')
                return
            }
            const parsedItems = parseImportPayload(raw)
            if (parsedItems.length === 0) {
                alert('The scanned QR code does not contain a supported VPN link.')
                return
            }
            for (const parsed of parsedItems) {
                addProfile({
                    ...createDefaultProfile(),
                    name: parsed.name,
                    serverAddress: parsed.config.address,
                    protocol: parsed.protocol,
                    port: parsed.config.port,
                    username: parsed.username || '',
                    password: parsed.password || '',
                    ikev2AuthType: parsed.ikev2AuthType,
                    ikev2RemoteId: parsed.ikev2RemoteId,
                    openvpnConfig: parsed.openvpnConfig,
                    singboxConfig: (parsed.protocol === 'ikev2' || parsed.protocol === 'openvpn') ? undefined : parsed.config
                })
            }
            alert(`Imported ${parsedItems.length} profile(s) from QR image!`)
        } catch (err) {
            console.error('QR image scan failed:', err)
            alert('Failed to decode QR image.')
        }
    }

    // Import profiles from JSON backup, WireGuard .conf, sing-box JSON, Clash YAML, or URI list
    const handleImport = async () => {
        const api = window.electronAPI
        if (!api) return
        try {
            const result = await api.showOpenDialog({
                title: 'Import Profiles',
                filters: [
                    { name: 'VPN Configs & Backups', extensions: ['json', 'ovpn', 'conf', 'yaml', 'yml', 'txt'] },
                    { name: 'OpenVPN Profiles (.ovpn)', extensions: ['ovpn'] },
                    { name: 'All Files', extensions: ['*'] }
                ],
                properties: ['openFile']
            })

            if (!result.canceled && result.filePaths && result.filePaths.length > 0) {
                const filePath = result.filePaths[0]
                const fileBaseName = filePath.split(/[/\\]/).pop()?.replace(/\.[^.]+$/, '') || undefined
                const readResult = await api.readFile(filePath)

                if (readResult.success && readResult.content) {
                    const content = readResult.content
                    let imported = 0

                    // First check if this is a SecureVPN JSON backup ({ profiles: [...] })
                    let handledBackup = false
                    try {
                        const importData = JSON.parse(content)
                        if (importData && Array.isArray(importData.profiles)) {
                            handledBackup = true
                            for (const profile of importData.profiles) {
                                const newProfile: VpnProfile = {
                                    ...profile,
                                    id: crypto.randomUUID(),
                                    createdAt: Date.now(),
                                    password: profile.password || ''
                                }
                                addProfile(newProfile)
                                imported++
                            }
                        }
                    } catch {
                        // Not a SecureVPN JSON backup; fall through to universal payload parser
                    }

                    if (!handledBackup) {
                        const parsedLinks = parseImportPayload(content, fileBaseName)
                        if (parsedLinks.length === 0) {
                            alert('Could not find any supported VPN profiles in this file.\nSupported: OpenVPN (.ovpn), SecureVPN JSON, sing-box JSON, Clash/Mihomo YAML, WireGuard .conf, or share URI lists.')
                            return
                        }
                        for (const parsed of parsedLinks) {
                            addProfile({
                                ...createDefaultProfile(),
                                name: parsed.name,
                                serverAddress: parsed.config.address,
                                protocol: parsed.protocol,
                                port: parsed.config.port,
                                username: parsed.username || '',
                                password: parsed.password || '',
                                ikev2AuthType: parsed.ikev2AuthType,
                                ikev2RemoteId: parsed.ikev2RemoteId,
                                singboxConfig: parsed.protocol === 'ikev2' ? undefined : parsed.config
                            })
                            imported++
                        }
                    }

                    alert(`Imported ${imported} profile(s) successfully!`)
                } else {
                    alert('Failed to read file: ' + readResult.error)
                }
            }
        } catch (error) {
            console.error('Import error:', error)
            alert('Failed to import profiles. Make sure the file is a valid VPN config or backup.')
        }
    }

    // Import profile(s) from clipboard (URIs, WireGuard .conf, sing-box JSON, Clash YAML, or Base64)
    const handleImportFromClipboard = async () => {
        try {
            const text = await navigator.clipboard.readText()
            if (!text.trim()) {
                alert('Clipboard is empty')
                return
            }

            const parsedItems = parseImportPayload(text.trim())
            if (parsedItems.length === 0) {
                alert('Unsupported clipboard format. Supported:\n• vless://, vmess://, trojan://, ss://\n• hy2://, hysteria2://, tuic://, anytls://\n• wireguard://, wg://, or WireGuard .conf\n• sing-box JSON or Clash/Mihomo YAML')
                return
            }

            for (const parsed of parsedItems) {
                const newProfile: VpnProfile = {
                    ...createDefaultProfile(),
                    name: parsed.name,
                    serverAddress: parsed.config.address,
                    protocol: parsed.protocol,
                    port: parsed.config.port,
                    username: parsed.username || '',
                    password: parsed.password || '',
                    ikev2AuthType: parsed.ikev2AuthType,
                    ikev2RemoteId: parsed.ikev2RemoteId,
                    openvpnConfig: parsed.openvpnConfig,
                    singboxConfig: (parsed.protocol === 'ikev2' || parsed.protocol === 'openvpn') ? undefined : parsed.config
                }
                addProfile(newProfile)
            }

            if (parsedItems.length === 1) {
                alert(`Imported "${parsedItems[0].name}" successfully!`)
            } else {
                alert(`Imported ${parsedItems.length} profiles successfully!`)
            }
        } catch (error) {
            console.error('Clipboard import error:', error)
            alert('Failed to read clipboard. Make sure you have copied a valid VPN link or config.')
        }
    }

    const openAddSubModal = () => {
        setEditingSub(false)
        setSubFormData({ id: '', name: '', url: '' })
        setIsSubModalOpen(true)
    }

    const openEditSubModal = (sub: any) => {
        setEditingSub(true)
        setSubFormData({ id: sub.id, name: sub.name, url: sub.url })
        setIsSubModalOpen(true)
    }

    const handleSaveSub = async () => {
        if (!subFormData.url.trim()) return
        setIsAddingSub(true)
        try {
            if (editingSub) {
                // We need `updateSubscription` from VpnContext
                // which is already imported and available!
                updateSubscription({ ...subscriptions.find(s => s.id === subFormData.id)!, name: subFormData.name, url: subFormData.url })
                // Also trigger a refresh if URL changed, or just save
            } else {
                await addSubscription(subFormData.url.trim(), subFormData.name.trim())
            }
            setIsSubModalOpen(false)
        } catch (e) {
            alert('Failed to save subscription: ' + String(e))
        } finally {
            setIsAddingSub(false)
        }
    }

    // Keyboard shortcuts: Ctrl+V (paste link) and Ctrl+R (test ping on selected profile)
    useEffect(() => {
        const handleKeyDown = (e: KeyboardEvent) => {
            if (isModalOpen || isSubModalOpen) return
            if (e.key === 'Escape' && actionTarget) {
                e.preventDefault()
                closeActions(true)
                return
            }

            const activeElement = document.activeElement
            const isInputFocused = activeElement?.tagName === 'INPUT' ||
                activeElement?.tagName === 'TEXTAREA' || activeElement?.tagName === 'SELECT' ||
                (activeElement as HTMLElement)?.isContentEditable

            if (isInputFocused) return

            if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'v') {
                e.preventDefault()
                handleImportFromClipboard()
            } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'r') {
                e.preventDefault()
                const target = currentProfile || profiles[0]
                if (target) {
                    testSingleProfile(target.id, pingMode)
                }
            }
        }

        window.addEventListener('keydown', handleKeyDown)
        return () => window.removeEventListener('keydown', handleKeyDown)
    }, [isModalOpen, isSubModalOpen, actionTarget, currentProfile, profiles, pingMode, testSingleProfile])

    return (
        <div className="profiles-screen">
            <div className="profiles-scroll">
            <div className="card-header profiles-header">
                <h2 className="card-title">{t('profiles.title')}</h2>
                <div className="profiles-controls">
                    <input
                        ref={qrFileInputRef}
                        type="file"
                        accept="image/*"
                        style={{ display: 'none' }}
                        onChange={e => {
                            const f = e.target.files?.[0]
                            e.target.value = ''
                            if (f) void handleScanQrImageFile(f)
                        }}
                    />
                    <button className="btn btn-secondary" onClick={handleImportFromClipboard} title="Import from clipboard (V2Ray link)">
                        <Clipboard size={18} />
                        {t('profiles.pasteLink')}
                    </button>
                    <button className="btn btn-secondary" onClick={() => qrFileInputRef.current?.click()} title="Scan QR code from local image file">
                        <ImageIcon size={18} />
                        {t('profiles.scanQr')}
                    </button>
                    <button className="btn btn-secondary" onClick={handleImport} title="Import profiles">
                        <Download size={18} />
                        {t('profiles.import')}
                    </button>
                    <button className="btn btn-secondary" onClick={() => void handleExport()} title="Export profiles" disabled={profiles.length === 0}>
                        <Upload size={18} />
                        {t('profiles.export')}
                    </button>
                    <button className="btn btn-primary" onClick={openAddModal}>
                        <Plus size={18} />
                        {t('profiles.addProfile')}
                    </button>
                </div>
            </div>

            {/* Subscriptions Section */}
            <div className="card-header" style={{ marginTop: 'var(--spacing-lg)' }}>
                <h3 className="card-title" style={{ fontSize: '1.1rem' }}>Subscriptions</h3>
                <div style={{ display: 'flex', gap: 'var(--spacing-sm)' }}>
                    <button className="btn btn-primary" onClick={openAddSubModal} disabled={isAddingSub}>
                        {isAddingSub ? <RefreshCw size={18} className="spin-animation" /> : <LinkIcon size={18} />}
                        Add Sub
                    </button>
                </div>
            </div>

            {subscriptions.length > 0 && (
                <div className="profile-subscriptions">
                    <div 
                        className={`profile-card ${selectedSubId === null ? 'selected' : ''}`} 
                        onClick={() => chooseSubscription(null)}
                        style={{ padding: '8px 16px', cursor: 'pointer', borderRadius: '8px', flexShrink: 0, minHeight: 'auto' }}
                    >
                        <strong>All Profiles</strong>
                    </div>
                    {subscriptions.map(sub => (
                        <div 
                            key={sub.id} 
                            className={`profile-card ${selectedSubId === sub.id ? 'selected' : ''}`} 
                            onClick={() => chooseSubscription(sub.id)}
                            style={{ padding: '8px 16px', cursor: 'pointer', borderRadius: '8px', display: 'flex', alignItems: 'center', gap: '8px', flexShrink: 0, minHeight: 'auto' }}
                        >
                            <strong>{sub.name}</strong>
                            <button className="title-bar-button" onClick={(e) => { e.stopPropagation(); refreshSubscription(sub.id); }} title="Refresh" disabled={refreshingSubIds?.includes(sub.id)} style={{ padding: '2px' }}>
                                <RefreshCw size={14} className={refreshingSubIds?.includes(sub.id) ? 'spin-animation' : ''} />
                            </button>
                            <button className="title-bar-button" onClick={(e) => { e.stopPropagation(); openEditSubModal(sub); }} title="Edit" style={{ padding: '2px' }}>
                                <Edit2 size={14} />
                            </button>
                            <button className="title-bar-button" onClick={(e) => { e.stopPropagation(); deleteSubscription(sub.id); if(selectedSubId === sub.id) chooseSubscription(null); }} title="Delete" style={{ padding: '2px', color: 'var(--accent-red)' }}>
                                <Trash2 size={14} />
                            </button>
                        </div>
                    ))}
                </div>
            )}

            {/* Show stats for selected subscription */}
            {selectedSubId && subscriptions.find(s => s.id === selectedSubId) && (
                <div style={{ marginBottom: 'var(--spacing-lg)' }}>
                    {(() => {
                        const sub = subscriptions.find(s => s.id === selectedSubId)!
                        const used = sub.upload + sub.download
                        const percent = sub.total > 0 ? Math.min(100, Math.round((used / sub.total) * 100)) : 0
                        const gbUsed = (used / (1024 * 1024 * 1024)).toFixed(2)
                        const gbTotal = sub.total > 0 ? (sub.total / (1024 * 1024 * 1024)).toFixed(2) : '∞'
                        let daysLeft = '∞'
                        if (sub.expire > 0) {
                            const diff = sub.expire * 1000 - Date.now()
                            if (diff > 0) {
                                daysLeft = Math.ceil(diff / (1000 * 60 * 60 * 24)).toString()
                            } else {
                                daysLeft = 'Expired'
                            }
                        }
                        return (
                            <div className="profile-card" style={{ cursor: 'default' }}>
                                <div className="profile-icon"><Database size={24} /></div>
                                <div className="profile-info" style={{ flex: 2 }}>
                                    <div className="profile-name">{sub.name} Stats</div>
                                    <div className="profile-server" style={{ fontSize: '0.8rem' }}>
                                        {gbUsed}GB / {gbTotal}GB • {daysLeft} Days left
                                    </div>
                                </div>
                                <div style={{ flex: 1, padding: '0 var(--spacing-md)' }}>
                                    {sub.total > 0 && (
                                        <div style={{ width: '100%', height: '6px', background: 'var(--surface-light)', borderRadius: '3px', overflow: 'hidden' }}>
                                            <div style={{ width: `${percent}%`, height: '100%', background: percent > 90 ? 'var(--danger)' : 'var(--primary)' }}></div>
                                        </div>
                                    )}
                                </div>
                            </div>
                        )
                    })()}
                </div>
            )}

            <div className="card-header profiles-header profiles-server-header">
                <h3 className="card-title" style={{ fontSize: '1.1rem' }}>
                    Servers {displayedProfiles.length > 0 && <span style={{ fontSize: '0.85rem', color: 'var(--text-secondary)', fontWeight: 400 }}>({displayedProfiles.length})</span>}
                </h3>

                <div className="profiles-controls">
                    <label className="profiles-sort">
                        <ArrowDownWideNarrow size={14} aria-hidden="true" />
                        <span>Sort by</span>
                        <select ref={sortControl} value={profileSort} onChange={event =>
                            setProfileSort(event.target.value === 'ping' ? 'ping' : 'default')}>
                            <option value="default">Default</option>
                            <option value="ping">Ping</option>
                        </select>
                    </label>
                    {displayedProfiles.length > 0 && <>
                        {/* Segmented control: [Real delay] [TCP] */}
                        <div className="ping-mode-group">
                            <button 
                                type="button" 
                                className={`ping-mode-btn ${pingMode === 'real' ? 'active' : ''}`}
                                aria-pressed={pingMode === 'real'}
                                onClick={() => setPingMode('real')}
                                title="Real delay through proxy tunnel via Google (V2rayN True Real Delay)"
                            >
                                Real delay
                            </button>
                            <button 
                                type="button" 
                                className={`ping-mode-btn ${pingMode === 'tcp' ? 'active' : ''}`}
                                aria-pressed={pingMode === 'tcp'}
                                onClick={() => setPingMode('tcp')}
                                title="Direct TCP latency to server relay"
                            >
                                TCP
                            </button>
                        </div>

                        {/* Test all button */}
                        <button 
                            className="btn btn-primary" 
                            style={{ display: 'flex', alignItems: 'center', gap: '6px', padding: '5px 14px', fontSize: '0.85rem' }}
                            onClick={() => testAllPings(pingMode, displayedProfiles.map(p => p.id))}
                            disabled={isTestingPings || displayedProfiles.length === 0}
                            title={`Test all servers using ${pingMode.toUpperCase()}`}
                        >
                            {isTestingPings ? (
                                <RefreshCw size={14} className="spin-animation" />
                            ) : (
                                <Play size={14} fill="currentColor" />
                            )}
                            {isTestingPings ? `${pingProgress.done}/${pingProgress.total}` : 'Test all'}
                        </button>

                        {isTestingPings && <button className="btn btn-secondary" onClick={() => void cancelPings()}>Stop</button>}
                        <button 
                            className="title-bar-button" 
                            onClick={clearPings} 
                            aria-label="Clear ping results"
                            title="Clear all ping results"
                        >
                            <RotateCcw size={14} />
                        </button>
                    </>}
                </div>
            </div>

            {displayedProfiles.length === 0 ? (
                <div className="empty-state">
                    <Globe size={64} />
                    <h3 className="empty-state-title">No Profiles Yet</h3>
                    <p className="empty-state-description">
                        Create your first VPN profile to get started
                    </p>
                    <button className="btn btn-primary" onClick={openAddModal}>
                        <Plus size={18} />
                        Create Profile
                    </button>
                </div>
            ) : (
                <>
                    <p className="profiles-hint" id="profile-actions-hint">Right-click or hold a profile for actions. Keyboard: Shift + F10.</p>
                    <ul className="config-list" aria-label="VPN profiles">
                        {displayedProfiles.map(profile => (
                            <ProfileListCard
                                key={profile.id}
                                profile={profile}
                                subscriptions={subscriptions}
                                forceXhttpStreamUp={settings.forceXhttpStreamUp}
                                selected={currentProfile?.id === profile.id}
                                actionTarget={actionProfile?.id === profile.id}
                                testing={pingingIds.has(profile.id)}
                                canPing={!isTestingPings}
                                onSelect={() => { closeActions(); selectProfile(profile) }}
                                onActions={(trigger, keyboard) => showActions(profile.id, trigger, keyboard)}
                                onPing={() => void testSingleProfile(profile.id, pingMode)}
                            />
                        ))}
                    </ul>
                </>
            )}
            </div>

            {actionProfile && (
                <section className="profile-action-bar" aria-label="Profile actions">
                    <div className="profile-action-target">
                        <div className="profile-action-caption">Profile actions</div>
                        <div className="profile-action-name" title={actionProfile.name} dir="auto">{actionProfile.name}</div>
                    </div>
                    <div className="profile-action-buttons">
                        <button className="profile-action-button" type="button" ref={editAction}
                            onClick={() => { closeActions(); openEditModal(actionProfile) }}>
                            <Edit2 size={15} aria-hidden="true" /> Edit
                        </button>
                        <button className="profile-action-button" type="button" onClick={() => void shareProfile(actionProfile)}
                            title={actionProfile.protocol === 'openconnect' || (!actionProfile.singboxConfig?.uuid && !(actionProfile.protocol === 'wireguard' && actionProfile.singboxConfig?.wgPrivateKey))
                                ? 'Export this profile as JSON without its login password' : 'Copy the share link, including profile credentials'}>
                            <Share2 size={15} aria-hidden="true" /> Share
                        </button>
                        {buildShareableUri(actionProfile) && (
                            <button className="profile-action-button" type="button" onClick={() => openQrForProfile(actionProfile)}
                                title="Generate local offline QR code">
                                <QrCode size={15} aria-hidden="true" /> {t('profiles.qr')}
                            </button>
                        )}
                        <button className="profile-action-button danger" type="button" onClick={() => handleDelete(actionProfile)}>
                            <Trash2 size={15} aria-hidden="true" /> Delete
                        </button>
                        <button className="profile-action-button close" type="button" aria-label="Close profile actions"
                            title="Close (Esc)" onClick={() => closeActions(true)}>
                            <X size={16} aria-hidden="true" />
                        </button>
                    </div>
                    {shareStatus?.profileId === actionProfile.id && <p className="profile-action-status" role="status">{shareStatus.message}</p>}
                </section>
            )}

            {/* Add/Edit Modal */}
            {isModalOpen && (
                <div className="modal-overlay" onClick={() => setIsModalOpen(false)}>
                    <div className="modal" onClick={e => e.stopPropagation()}>
                        <div className="modal-header">
                            <h3 className="modal-title">
                                {editingProfile ? 'Edit Profile' : 'New Profile'}
                            </h3>
                            <button className="modal-close" onClick={() => setIsModalOpen(false)}>
                                <X size={20} />
                            </button>
                        </div>

                        <div className="modal-body">
                            <div className="form-group">
                                <label className="form-label">Profile Name *</label>
                                <input
                                    type="text"
                                    className="form-input"
                                    placeholder="My VPN Server"
                                    value={formData.name}
                                    onChange={e => handleChange('name', e.target.value)}
                                />
                            </div>

                            <div className="form-group">
                                <label className="form-label">Server Address *</label>
                                <input
                                    type="text"
                                    className="form-input"
                                    placeholder="vpn.example.com"
                                    value={formData.serverAddress}
                                    onChange={e => handleChange('serverAddress', e.target.value)}
                                />
                            </div>

                            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 'var(--spacing-md)' }}>
                                <div className="form-group">
                                    <label className="form-label">Protocol</label>
                                    <select
                                        className="form-input form-select"
                                        value={formData.protocol}
                                        onChange={e => {
                                            const nextProto = e.target.value as VpnProtocol
                                            setFormData(prev => ({
                                                ...prev,
                                                protocol: nextProto,
                                                port: nextProto === 'ikev2'
                                                    ? (prev.port === 443 ? 500 : prev.port)
                                                    : nextProto === 'openvpn'
                                                        ? (prev.port === 443 || prev.port === 500 ? 1194 : prev.port)
                                                        : ((prev.protocol === 'ikev2' && prev.port === 500) || (prev.protocol === 'openvpn' && prev.port === 1194) ? 443 : prev.port)
                                            }))
                                        }}
                                    >
                                        {Object.entries(PROTOCOL_INFO).map(([key, info]) => (
                                            <option key={key} value={key}>{info.displayName}</option>
                                        ))}
                                    </select>
                                </div>

                                <div className="form-group">
                                    <label className="form-label">Port</label>
                                    <input
                                        type="number"
                                        className="form-input"
                                        value={formData.port}
                                        onChange={e => {
                                            const val = e.target.value
                                            const num = parseInt(val, 10)
                                            handleChange('port', isNaN(num) ? 443 : num)
                                        }}
                                    />
                                </div>
                            </div>

                            {formData.protocol === 'ikev2' && (
                                <div style={{ marginTop: 'var(--spacing-md)', borderTop: '1px solid var(--border)', paddingTop: 'var(--spacing-md)' }}>
                                    <p className="text-muted" style={{ marginBottom: 'var(--spacing-sm)', fontSize: 12 }}>
                                        Native Windows IKEv2 / IPsec (AES-256 / SHA-256 / DH14). Supports EAP-MSCHAPv2 (Username &amp; Password).
                                    </p>

                                    <div className="form-group">
                                        <label className="form-label">Authentication Type</label>
                                        <select
                                            className="form-input form-select"
                                            value={formData.ikev2AuthType || 'eap'}
                                            onChange={e => handleChange('ikev2AuthType', e.target.value as 'eap' | 'psk')}
                                        >
                                            <option value="eap">EAP-MSCHAPv2 (Username &amp; Password — Windows &amp; Android)</option>
                                            <option value="psk">Pre-Shared Key / PSK (Android 11+ only)</option>
                                        </select>
                                    </div>

                                    {(formData.ikev2AuthType || 'eap') === 'eap' ? (
                                        <>
                                            <div className="form-group">
                                                <label className="form-label">Username *</label>
                                                <input
                                                    type="text"
                                                    className="form-input"
                                                    placeholder="username"
                                                    value={formData.username}
                                                    onChange={e => handleChange('username', e.target.value)}
                                                />
                                            </div>

                                            <div className="form-group">
                                                <label className="form-label">Password *</label>
                                                <input
                                                    type="password"
                                                    className="form-input"
                                                    placeholder="••••••••"
                                                    value={formData.password}
                                                    onChange={e => handleChange('password', e.target.value)}
                                                />
                                            </div>
                                        </>
                                    ) : (
                                        <div className="form-group">
                                            <label className="form-label">Pre-Shared Key (PSK) *</label>
                                            <input
                                                type="password"
                                                className="form-input"
                                                placeholder="Shared secret key"
                                                value={formData.password}
                                                onChange={e => handleChange('password', e.target.value)}
                                            />
                                        </div>
                                    )}

                                    <div className="form-group">
                                        <label className="form-label">Remote ID / Identity (Optional)</label>
                                        <input
                                            type="text"
                                            className="form-input"
                                            placeholder={formData.serverAddress || 'vpn.example.com'}
                                            value={formData.ikev2RemoteId || ''}
                                            onChange={e => handleChange('ikev2RemoteId', e.target.value || undefined)}
                                        />
                                    </div>
                                </div>
                            )}

                            {formData.protocol === 'openvpn' && (
                                <div style={{ marginTop: 'var(--spacing-md)', borderTop: '1px solid var(--border)', paddingTop: 'var(--spacing-md)' }}>
                                    <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 8, marginBottom: 'var(--spacing-sm)' }}>
                                        <p className="text-muted" style={{ margin: 0, fontSize: 12 }}>
                                            OpenVPN SSL/TLS tunnel (Wintun on Windows, native OpenVPN on Linux). Import a <code>.ovpn</code> file or paste it below.
                                        </p>
                                        <button
                                            type="button"
                                            className="btn btn-secondary"
                                            style={{ flexShrink: 0, padding: '6px 12px', fontSize: 12 }}
                                            onClick={async () => {
                                                const api = window.electronAPI
                                                if (!api) return
                                                const res = await api.showOpenDialog({
                                                    title: 'Import OpenVPN (.ovpn) Profile',
                                                    filters: [
                                                        { name: 'OpenVPN Profiles', extensions: ['ovpn', 'conf'] },
                                                        { name: 'All Files', extensions: ['*'] }
                                                    ],
                                                    properties: ['openFile']
                                                })
                                                if (!res.canceled && res.filePaths?.[0]) {
                                                    const fp = res.filePaths[0]
                                                    const base = fp.split(/[/\\]/).pop()?.replace(/\.[^.]+$/, '') || ''
                                                    const read = await api.readFile(fp)
                                                    if (read.success && read.content) {
                                                        const parsed = parseOvpnConfig(read.content, base)
                                                        if (!parsed || !parsed.openvpnConfig) {
                                                            alert('The selected file does not look like a valid OpenVPN (.ovpn) config.')
                                                            return
                                                        }
                                                        setFormData(prev => ({
                                                            ...prev,
                                                            name: prev.name.trim() || parsed.name,
                                                            serverAddress: parsed.config.address,
                                                            port: parsed.config.port,
                                                            openvpnConfig: {
                                                                ...parsed.openvpnConfig!,
                                                                keyPassphrase: prev.openvpnConfig?.keyPassphrase
                                                            }
                                                        }))
                                                    }
                                                }
                                            }}
                                        >
                                            <Upload size={14} /> Import .ovpn
                                        </button>
                                    </div>

                                    <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 'var(--spacing-md)' }}>
                                        <div className="form-group">
                                            <label className="form-label">Username {formData.openvpnConfig?.requiresAuth ? '*' : '(Optional)'}</label>
                                            <input
                                                type="text"
                                                className="form-input"
                                                placeholder="OpenVPN username"
                                                value={formData.username}
                                                onChange={e => handleChange('username', e.target.value)}
                                            />
                                        </div>
                                        <div className="form-group">
                                            <label className="form-label">Password {formData.openvpnConfig?.requiresAuth ? '*' : '(Optional)'}</label>
                                            <input
                                                type="password"
                                                className="form-input"
                                                placeholder="••••••••"
                                                value={formData.password}
                                                onChange={e => handleChange('password', e.target.value)}
                                            />
                                        </div>
                                    </div>

                                    <div className="form-group">
                                        <label className="form-label">Private Key Passphrase (Optional)</label>
                                        <input
                                            type="password"
                                            className="form-input"
                                            placeholder="Only if private key is encrypted"
                                            value={formData.openvpnConfig?.keyPassphrase || ''}
                                            onChange={e => setFormData(prev => ({
                                                ...prev,
                                                openvpnConfig: {
                                                    ovpnContent: prev.openvpnConfig?.ovpnContent || '',
                                                    ...prev.openvpnConfig,
                                                    keyPassphrase: e.target.value || undefined
                                                }
                                            }))}
                                        />
                                    </div>

                                    <div className="form-group">
                                        <label className="form-label">OpenVPN Configuration (.ovpn) *</label>
                                        <textarea
                                            className="form-input"
                                            rows={6}
                                            spellCheck={false}
                                            style={{ fontFamily: 'monospace', fontSize: 11.5, resize: 'vertical' }}
                                            placeholder={'client\ndev tun\nproto udp\nremote vpn.example.com 1194\n...'}
                                            value={formData.openvpnConfig?.ovpnContent || ''}
                                            onChange={e => {
                                                const text = e.target.value
                                                const parsed = parseOvpnConfig(text, formData.name)
                                                setFormData(prev => ({
                                                    ...prev,
                                                    serverAddress: parsed?.config.address || prev.serverAddress,
                                                    port: parsed?.config.port || prev.port,
                                                    openvpnConfig: {
                                                        ...prev.openvpnConfig,
                                                        ...parsed?.openvpnConfig,
                                                        ovpnContent: text,
                                                        keyPassphrase: prev.openvpnConfig?.keyPassphrase
                                                    }
                                                }))
                                            }}
                                        />
                                    </div>
                                </div>
                            )}

                            {formData.protocol === 'openconnect' && (
                                <>
                                    <div className="form-group">
                                        <label className="form-label">Username</label>
                                        <input
                                            type="text"
                                            className="form-input"
                                            placeholder="username"
                                            value={formData.username}
                                            onChange={e => handleChange('username', e.target.value)}
                                        />
                                    </div>

                                    <div className="form-group">
                                        <label className="form-label">Password</label>
                                        <input
                                            type="password"
                                            className="form-input"
                                            placeholder="••••••••"
                                            value={formData.password}
                                            onChange={e => handleChange('password', e.target.value)}
                                        />
                                    </div>

                                    <div className="form-group">
                                        <label className="form-label">Authentication Type</label>
                                        <select
                                            className="form-input form-select"
                                            value={formData.authType}
                                            onChange={e => handleChange('authType', e.target.value as AuthType)}
                                        >
                                            <option value="password">Password</option>
                                            <option value="certificate">Certificate</option>
                                            <option value="both">Password + Certificate</option>
                                        </select>
                                    </div>

                                    <div className="form-group">
                                        <label className="form-checkbox">
                                            <input
                                                type="checkbox"
                                                checked={formData.skipCertificateVerification}
                                                onChange={e => handleChange('skipCertificateVerification', e.target.checked)}
                                            />
                                            Skip SSL certificate verification
                                        </label>
                                    </div>
                                </>
                            )}

                            {formData.protocol === 'ikev2' && (
                                <div style={{ marginTop: 'var(--spacing-md)', borderTop: '1px solid var(--border)', paddingTop: 'var(--spacing-md)' }}>
                                    <p className="text-muted" style={{ marginBottom: 'var(--spacing-sm)', fontSize: 12 }}>
                                        Native Windows IKEv2 / IPsec (AES-256 / SHA-256 / DH14). Supports EAP-MSCHAPv2 (Username &amp; Password).
                                    </p>

                                    <div className="form-group">
                                        <label className="form-label">Authentication Type</label>
                                        <select
                                            className="form-input form-select"
                                            value={formData.ikev2AuthType || 'eap'}
                                            onChange={e => handleChange('ikev2AuthType', e.target.value as 'eap' | 'psk')}
                                        >
                                            <option value="eap">EAP-MSCHAPv2 (Username &amp; Password — Windows &amp; Android)</option>
                                            <option value="psk">Pre-Shared Key / PSK (Android 11+ only)</option>
                                        </select>
                                    </div>

                                    {(formData.ikev2AuthType || 'eap') === 'eap' ? (
                                        <>
                                            <div className="form-group">
                                                <label className="form-label">Username *</label>
                                                <input
                                                    type="text"
                                                    className="form-input"
                                                    placeholder="username"
                                                    value={formData.username}
                                                    onChange={e => handleChange('username', e.target.value)}
                                                />
                                            </div>

                                            <div className="form-group">
                                                <label className="form-label">Password *</label>
                                                <input
                                                    type="password"
                                                    className="form-input"
                                                    placeholder="••••••••"
                                                    value={formData.password}
                                                    onChange={e => handleChange('password', e.target.value)}
                                                />
                                            </div>
                                        </>
                                    ) : (
                                        <div className="form-group">
                                            <label className="form-label">Pre-Shared Key (PSK) *</label>
                                            <input
                                                type="password"
                                                className="form-input"
                                                placeholder="Shared secret key"
                                                value={formData.password}
                                                onChange={e => handleChange('password', e.target.value)}
                                            />
                                        </div>
                                    )}

                                    <div className="form-group">
                                        <label className="form-label">Remote ID / Identity (Optional)</label>
                                        <input
                                            type="text"
                                            className="form-input"
                                            placeholder={formData.serverAddress || 'vpn.example.com'}
                                            value={formData.ikev2RemoteId || ''}
                                            onChange={e => handleChange('ikev2RemoteId', e.target.value || undefined)}
                                        />
                                    </div>
                                </div>
                            )}

                            {formData.protocol === 'openvpn' && (
                                <div style={{ marginTop: 'var(--spacing-md)', borderTop: '1px solid var(--border)', paddingTop: 'var(--spacing-md)' }}>
                                    <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 8, marginBottom: 'var(--spacing-sm)' }}>
                                        <p className="text-muted" style={{ margin: 0, fontSize: 12 }}>
                                            OpenVPN SSL/TLS tunnel (Wintun on Windows, native OpenVPN on Linux). Import a <code>.ovpn</code> file or paste it below.
                                        </p>
                                        <button
                                            type="button"
                                            className="btn btn-secondary"
                                            style={{ flexShrink: 0, padding: '6px 12px', fontSize: 12 }}
                                            onClick={async () => {
                                                const api = window.electronAPI
                                                if (!api) return
                                                const res = await api.showOpenDialog({
                                                    title: 'Import OpenVPN (.ovpn) Profile',
                                                    filters: [
                                                        { name: 'OpenVPN Profiles', extensions: ['ovpn', 'conf'] },
                                                        { name: 'All Files', extensions: ['*'] }
                                                    ],
                                                    properties: ['openFile']
                                                })
                                                if (!res.canceled && res.filePaths?.[0]) {
                                                    const fp = res.filePaths[0]
                                                    const base = fp.split(/[/\\]/).pop()?.replace(/\.[^.]+$/, '') || ''
                                                    const read = await api.readFile(fp)
                                                    if (read.success && read.content) {
                                                        const parsed = parseOvpnConfig(read.content, base)
                                                        if (!parsed || !parsed.openvpnConfig) {
                                                            alert('The selected file does not look like a valid OpenVPN (.ovpn) config.')
                                                            return
                                                        }
                                                        setFormData(prev => ({
                                                            ...prev,
                                                            name: prev.name.trim() || parsed.name,
                                                            serverAddress: parsed.config.address,
                                                            port: parsed.config.port,
                                                            openvpnConfig: {
                                                                ...parsed.openvpnConfig!,
                                                                keyPassphrase: prev.openvpnConfig?.keyPassphrase
                                                            }
                                                        }))
                                                    }
                                                }
                                            }}
                                        >
                                            <Upload size={14} /> Import .ovpn
                                        </button>
                                    </div>

                                    <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 'var(--spacing-md)' }}>
                                        <div className="form-group">
                                            <label className="form-label">Username {formData.openvpnConfig?.requiresAuth ? '*' : '(Optional)'}</label>
                                            <input
                                                type="text"
                                                className="form-input"
                                                placeholder="OpenVPN username"
                                                value={formData.username}
                                                onChange={e => handleChange('username', e.target.value)}
                                            />
                                        </div>
                                        <div className="form-group">
                                            <label className="form-label">Password {formData.openvpnConfig?.requiresAuth ? '*' : '(Optional)'}</label>
                                            <input
                                                type="password"
                                                className="form-input"
                                                placeholder="••••••••"
                                                value={formData.password}
                                                onChange={e => handleChange('password', e.target.value)}
                                            />
                                        </div>
                                    </div>

                                    <div className="form-group">
                                        <label className="form-label">Private Key Passphrase (Optional)</label>
                                        <input
                                            type="password"
                                            className="form-input"
                                            placeholder="Only if private key is encrypted"
                                            value={formData.openvpnConfig?.keyPassphrase || ''}
                                            onChange={e => setFormData(prev => ({
                                                ...prev,
                                                openvpnConfig: {
                                                    ovpnContent: prev.openvpnConfig?.ovpnContent || '',
                                                    ...prev.openvpnConfig,
                                                    keyPassphrase: e.target.value || undefined
                                                }
                                            }))}
                                        />
                                    </div>

                                    <div className="form-group">
                                        <label className="form-label">OpenVPN Configuration (.ovpn) *</label>
                                        <textarea
                                            className="form-input"
                                            rows={6}
                                            spellCheck={false}
                                            style={{ fontFamily: 'monospace', fontSize: 11.5, resize: 'vertical' }}
                                            placeholder={'client\ndev tun\nproto udp\nremote vpn.example.com 1194\n...'}
                                            value={formData.openvpnConfig?.ovpnContent || ''}
                                            onChange={e => {
                                                const text = e.target.value
                                                const parsed = parseOvpnConfig(text, formData.name)
                                                setFormData(prev => ({
                                                    ...prev,
                                                    serverAddress: parsed?.config.address || prev.serverAddress,
                                                    port: parsed?.config.port || prev.port,
                                                    openvpnConfig: {
                                                        ...prev.openvpnConfig,
                                                        ...parsed?.openvpnConfig,
                                                        ovpnContent: text,
                                                        keyPassphrase: prev.openvpnConfig?.keyPassphrase
                                                    }
                                                }))
                                            }}
                                        />
                                    </div>
                                </div>
                            )}

                            {formData.protocol === 'openconnect' && (
                                <div style={{ marginTop: 'var(--spacing-md)', borderTop: '1px solid var(--border)', paddingTop: 'var(--spacing-md)' }}>
                                    <div className="form-group">
                                        <label className="form-label">Group (Optional)</label>
                                        <input
                                            type="text"
                                            className="form-input"
                                            placeholder="Selected automatically when connecting"
                                            value={formData.openConnectGroupLabel || formData.openConnectGroup || ''}
                                            onChange={e => {
                                                const v = e.target.value
                                                setFormData(prev => ({
                                                    ...prev,
                                                    openConnectGroup: v || undefined,
                                                    openConnectGroupLabel: v || undefined
                                                }))
                                            }}
                                        />
                                        <p className="text-muted" style={{ fontSize: 11, marginTop: 4 }}>
                                            If the server offers multiple groups, you will be prompted to pick one at connect time.
                                        </p>
                                    </div>

                                    <div className="form-group">
                                        <label className="form-checkbox">
                                            <input
                                                type="checkbox"
                                                checked={formData.disableDtls}
                                                onChange={e => handleChange('disableDtls', e.target.checked)}
                                            />
                                            Disable DTLS (use TCP only)
                                        </label>
                                    </div>

                                    {!formData.disableDtls && (
                                        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 'var(--spacing-md)' }}>
                                            <div className="form-group">
                                                <label className="form-label">MTU Optimization</label>
                                                <input
                                                    type="number"
                                                    className="form-input"
                                                    placeholder="e.g. 1400"
                                                    value={formData.mtu || ''}
                                                    onChange={e => handleChange('mtu', parseInt(e.target.value) || undefined)}
                                                />
                                                <p className="text-muted" style={{ fontSize: 11 }}>Recommended: 1200-1400</p>
                                            </div>
                                            <div className="form-group">
                                                <label className="form-label">DTLS Ciphers</label>
                                                <input
                                                    type="text"
                                                    className="form-input"
                                                    placeholder="AES128-SHA..."
                                                    value={formData.dtlsCiphers || ''}
                                                    onChange={e => handleChange('dtlsCiphers', e.target.value)}
                                                />
                                            </div>
                                        </div>
                                    )}
                                </div>
                            )}

                            {/* sing-box protocols (VLESS, VMess, Trojan, Shadowsocks) */}
                            {['vless', 'vmess', 'trojan', 'shadowsocks'].includes(formData.protocol) && (
                                <div style={{ marginTop: 'var(--spacing-md)', borderTop: '1px solid var(--border)', paddingTop: 'var(--spacing-md)' }}>
                                    <p className="text-muted" style={{ marginBottom: 'var(--spacing-sm)', fontSize: 12 }}>
                                        ℹ️ For easier setup, use "Paste Link" to import from clipboard
                                    </p>

                                    <div className="form-group">
                                        <label className="form-label">
                                            {formData.protocol === 'shadowsocks' ? 'Password' : 'UUID'}
                                        </label>
                                        <input
                                            type="text"
                                            className="form-input"
                                            placeholder={formData.protocol === 'shadowsocks' ? 'password' : 'xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx'}
                                            value={formData.singboxConfig?.uuid || ''}
                                            onChange={e => {
                                                const config = formData.singboxConfig || {
                                                    uuid: '',
                                                    address: formData.serverAddress,
                                                    port: formData.port,
                                                    transport: 'tcp' as SingboxTransport,
                                                    security: 'tls' as SingboxSecurity
                                                }
                                                handleChange('singboxConfig', { ...config, uuid: e.target.value })
                                            }}
                                        />
                                    </div>

                                    <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 'var(--spacing-md)' }}>
                                        <div className="form-group">
                                            <label className="form-label">Transport</label>
                                            <select
                                                className="form-input form-select"
                                                value={formData.singboxConfig?.transport || 'tcp'}
                                                onChange={e => {
                                                    const config = formData.singboxConfig || {
                                                        uuid: '',
                                                        address: formData.serverAddress,
                                                        port: formData.port,
                                                        transport: 'tcp' as SingboxTransport,
                                                        security: 'tls' as SingboxSecurity
                                                    }
                                                    handleChange('singboxConfig', { ...config, transport: e.target.value as SingboxTransport })
                                                }}
                                            >
                                                <option value="tcp">TCP</option>
                                                <option value="ws">WebSocket</option>
                                                <option value="grpc">gRPC</option>
                                                <option value="httpupgrade">HTTP Upgrade</option>
                                                <option value="xhttp">XHTTP</option>
                                            </select>
                                        </div>

                                        <div className="form-group">
                                            <label className="form-label">Security</label>
                                            <select
                                                className="form-input form-select"
                                                value={formData.singboxConfig?.security || 'tls'}
                                                onChange={e => {
                                                    const config = formData.singboxConfig || {
                                                        uuid: '',
                                                        address: formData.serverAddress,
                                                        port: formData.port,
                                                        transport: 'tcp' as SingboxTransport,
                                                        security: 'tls' as SingboxSecurity
                                                    }
                                                    handleChange('singboxConfig', { ...config, security: e.target.value as SingboxSecurity })
                                                }}
                                            >
                                                <option value="none">None</option>
                                                <option value="tls">TLS</option>
                                                <option value="reality">Reality</option>
                                            </select>
                                        </div>
                                    </div>

                                    {formData.singboxConfig?.transport === 'ws' && (
                                        <div className="form-group">
                                            <label className="form-label">WebSocket Path</label>
                                            <input
                                                type="text"
                                                className="form-input"
                                                placeholder="/"
                                                value={formData.singboxConfig?.path || ''}
                                                onChange={e => {
                                                    const config = formData.singboxConfig!
                                                    handleChange('singboxConfig', { ...config, path: e.target.value })
                                                }}
                                            />
                                        </div>
                                    )}

                                    {formData.singboxConfig?.transport === 'xhttp' && (
                                        <div className="form-group">
                                            <label className="form-label" htmlFor="xhttp-mode">XHTTP Mode</label>
                                            <select
                                                id="xhttp-mode"
                                                className="form-input form-select"
                                                aria-describedby="xhttp-mode-description"
                                                value={formData.xhttpModeOverride || ''}
                                                onChange={e => handleChange('xhttpModeOverride', e.target.value || undefined)}
                                            >
                                                <option value="">Follow app setting ({effectiveXhttpMode({ ...formData, xhttpModeOverride: undefined }, settings.forceXhttpStreamUp)})</option>
                                                {XHTTP_MODES.map(mode => <option key={mode} value={mode}>{mode}</option>)}
                                            </select>
                                            <span className="text-muted" id="xhttp-mode-description"
                                                style={{ display: 'block', marginTop: 'var(--spacing-xs)', fontSize: 12 }}>
                                                Server link: {linkXhttpMode(formData.singboxConfig)}. Your choice is kept when the subscription refreshes. Reconnect to apply.
                                            </span>
                                        </div>
                                    )}

                                    {formData.singboxConfig?.security === 'tls' && (
                                        <>
                                            <div className="form-group">
                                                <label className="form-label">SNI (Server Name)</label>
                                                <input
                                                    type="text"
                                                    className="form-input"
                                                    placeholder="example.com"
                                                    value={formData.singboxConfig?.sni || ''}
                                                    onChange={e => {
                                                        const config = formData.singboxConfig!
                                                        handleChange('singboxConfig', { ...config, sni: e.target.value })
                                                    }}
                                                />
                                            </div>
                                            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 'var(--spacing-md)' }}>
                                                <div className="form-group">
                                                    <label className="form-label">Fingerprint</label>
                                                    <select
                                                        className="form-input form-select"
                                                        value={formData.singboxConfig?.fingerprint || 'chrome'}
                                                        onChange={e => {
                                                            const config = formData.singboxConfig!
                                                            handleChange('singboxConfig', { ...config, fingerprint: e.target.value })
                                                        }}
                                                    >
                                                        <option value="chrome">Chrome</option>
                                                        <option value="firefox">Firefox</option>
                                                        <option value="safari">Safari</option>
                                                        <option value="ios">iOS</option>
                                                        <option value="android">Android</option>
                                                        <option value="edge">Edge</option>
                                                        <option value="qq">QQ</option>
                                                        <option value="random">Random</option>
                                                        <option value="randomized">Randomized</option>
                                                    </select>
                                                </div>
                                                <div className="form-group">
                                                    <label className="form-label">ALPN</label>
                                                    <input
                                                        type="text"
                                                        className="form-input"
                                                        placeholder="h2, http/1.1 (comma separated)"
                                                        value={(formData.singboxConfig?.alpn || []).join(', ')}
                                                        onChange={e => {
                                                            const config = formData.singboxConfig!
                                                            const alpnArray = e.target.value.split(',').map(s => s.trim()).filter(Boolean)
                                                            handleChange('singboxConfig', { ...config, alpn: alpnArray.length > 0 ? alpnArray : undefined })
                                                        }}
                                                    />
                                                </div>
                                            </div>
                                        </>
                                    )}

                                    {formData.protocol === 'shadowsocks' && (
                                        <div className="form-group">
                                            <label className="form-label">Encryption Method</label>
                                            <select
                                                className="form-input form-select"
                                                value={formData.singboxConfig?.method || 'aes-256-gcm'}
                                                onChange={e => {
                                                    const config = formData.singboxConfig || {
                                                        uuid: '',
                                                        address: formData.serverAddress,
                                                        port: formData.port,
                                                        transport: 'tcp' as SingboxTransport,
                                                        security: 'none' as SingboxSecurity
                                                    }
                                                    handleChange('singboxConfig', { ...config, method: e.target.value })
                                                }}
                                            >
                                                <option value="aes-256-gcm">AES-256-GCM</option>
                                                <option value="aes-128-gcm">AES-128-GCM</option>
                                                <option value="chacha20-ietf-poly1305">ChaCha20-IETF-Poly1305</option>
                                                <option value="2022-blake3-aes-256-gcm">2022-Blake3-AES-256-GCM</option>
                                            </select>
                                        </div>
                                    )}
                                </div>
                            )}

                            {/* Hysteria2 / TUIC / AnyTLS */}
                            {['hysteria2', 'tuic', 'anytls'].includes(formData.protocol) && (
                                <div style={{ marginTop: 'var(--spacing-md)', borderTop: '1px solid var(--border)', paddingTop: 'var(--spacing-md)' }}>
                                    <p className="text-muted" style={{ marginBottom: 'var(--spacing-sm)', fontSize: 12 }}>
                                        ℹ️ Tip: Use "Paste Link" to import hy2://, tuic://, or anytls:// URIs directly
                                    </p>

                                    <div className="form-group">
                                        <label className="form-label">{formData.protocol === 'tuic' ? 'UUID' : 'Password'}</label>
                                        <input
                                            type="text"
                                            className="form-input"
                                            placeholder={formData.protocol === 'tuic' ? 'xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx' : 'password'}
                                            value={formData.singboxConfig?.uuid || ''}
                                            onChange={e => {
                                                const config = formData.singboxConfig || {
                                                    uuid: '',
                                                    address: formData.serverAddress,
                                                    port: formData.port,
                                                    transport: 'tcp' as SingboxTransport,
                                                    security: 'tls' as SingboxSecurity
                                                }
                                                handleChange('singboxConfig', { ...config, uuid: e.target.value })
                                            }}
                                        />
                                    </div>

                                    {formData.protocol === 'tuic' && (
                                        <>
                                            <div className="form-group">
                                                <label className="form-label">TUIC Password</label>
                                                <input
                                                    type="text"
                                                    className="form-input"
                                                    placeholder="password"
                                                    value={formData.singboxConfig?.tuicPassword || ''}
                                                    onChange={e => {
                                                        const config = formData.singboxConfig || {
                                                            uuid: '',
                                                            address: formData.serverAddress,
                                                            port: formData.port,
                                                            transport: 'tcp' as SingboxTransport,
                                                            security: 'tls' as SingboxSecurity
                                                        }
                                                        handleChange('singboxConfig', { ...config, tuicPassword: e.target.value })
                                                    }}
                                                />
                                            </div>
                                            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 'var(--spacing-md)' }}>
                                                <div className="form-group">
                                                    <label className="form-label">Congestion Control</label>
                                                    <select
                                                        className="form-input form-select"
                                                        value={formData.singboxConfig?.congestionControl || 'bbr'}
                                                        onChange={e => {
                                                            const config = formData.singboxConfig!
                                                            handleChange('singboxConfig', { ...config, congestionControl: e.target.value })
                                                        }}
                                                    >
                                                        <option value="bbr">BBR</option>
                                                        <option value="cubic">Cubic</option>
                                                        <option value="new_reno">New Reno</option>
                                                    </select>
                                                </div>
                                                <div className="form-group">
                                                    <label className="form-label">UDP Relay Mode</label>
                                                    <select
                                                        className="form-input form-select"
                                                        value={formData.singboxConfig?.udpRelayMode || 'native'}
                                                        onChange={e => {
                                                            const config = formData.singboxConfig!
                                                            handleChange('singboxConfig', { ...config, udpRelayMode: e.target.value })
                                                        }}
                                                    >
                                                        <option value="native">Native</option>
                                                        <option value="quic">QUIC</option>
                                                    </select>
                                                </div>
                                            </div>
                                        </>
                                    )}

                                    {formData.protocol === 'hysteria2' && (
                                        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 'var(--spacing-md)' }}>
                                            <div className="form-group">
                                                <label className="form-label">Port Hopping (mport)</label>
                                                <input
                                                    type="text"
                                                    className="form-input"
                                                    placeholder="e.g. 2000-3000"
                                                    value={formData.singboxConfig?.hysteriaMport || ''}
                                                    onChange={e => {
                                                        const config = formData.singboxConfig || {
                                                            uuid: '',
                                                            address: formData.serverAddress,
                                                            port: formData.port,
                                                            transport: 'tcp' as SingboxTransport,
                                                            security: 'tls' as SingboxSecurity
                                                        }
                                                        handleChange('singboxConfig', { ...config, hysteriaMport: e.target.value || undefined })
                                                    }}
                                                />
                                            </div>
                                            <div className="form-group">
                                                <label className="form-label">Obfs Type</label>
                                                <select
                                                    className="form-input form-select"
                                                    value={formData.singboxConfig?.hysteriaObfs || ''}
                                                    onChange={e => {
                                                        const config = formData.singboxConfig || {
                                                            uuid: '',
                                                            address: formData.serverAddress,
                                                            port: formData.port,
                                                            transport: 'tcp' as SingboxTransport,
                                                            security: 'tls' as SingboxSecurity
                                                        }
                                                        handleChange('singboxConfig', { ...config, hysteriaObfs: e.target.value || undefined })
                                                    }}
                                                >
                                                    <option value="">None</option>
                                                    <option value="salamander">Salamander</option>
                                                    <option value="gecko">Gecko</option>
                                                </select>
                                            </div>
                                        </div>
                                    )}

                                    <div className="form-group">
                                        <label className="form-label">SNI (Server Name)</label>
                                        <input
                                            type="text"
                                            className="form-input"
                                            placeholder="example.com"
                                            value={formData.singboxConfig?.sni || ''}
                                            onChange={e => {
                                                const config = formData.singboxConfig || {
                                                    uuid: '',
                                                    address: formData.serverAddress,
                                                    port: formData.port,
                                                    transport: 'tcp' as SingboxTransport,
                                                    security: 'tls' as SingboxSecurity
                                                }
                                                handleChange('singboxConfig', { ...config, sni: e.target.value || undefined })
                                            }}
                                        />
                                    </div>

                                    <div className="form-group">
                                        <label className="form-checkbox">
                                            <input
                                                type="checkbox"
                                                checked={Boolean(formData.singboxConfig?.allowInsecure)}
                                                onChange={e => {
                                                    const config = formData.singboxConfig || {
                                                        uuid: '',
                                                        address: formData.serverAddress,
                                                        port: formData.port,
                                                        transport: 'tcp' as SingboxTransport,
                                                        security: 'tls' as SingboxSecurity
                                                    }
                                                    handleChange('singboxConfig', { ...config, allowInsecure: e.target.checked })
                                                }}
                                            />
                                            Allow insecure TLS certificate
                                        </label>
                                    </div>
                                </div>
                            )}

                            {/* WireGuard / WARP */}
                            {formData.protocol === 'wireguard' && (
                                <div style={{ marginTop: 'var(--spacing-md)', borderTop: '1px solid var(--border)', paddingTop: 'var(--spacing-md)' }}>
                                    <p className="text-muted" style={{ marginBottom: 'var(--spacing-sm)', fontSize: 12 }}>
                                        ℹ️ Tip: Use "Import" for WireGuard .conf files or "Paste Link" for wireguard:// URIs
                                    </p>

                                    <div className="form-group">
                                        <label className="form-label">Private Key *</label>
                                        <input
                                            type="text"
                                            className="form-input"
                                            placeholder="Base64 private key"
                                            value={formData.singboxConfig?.wgPrivateKey || ''}
                                            onChange={e => {
                                                const config = formData.singboxConfig || {
                                                    uuid: '',
                                                    address: formData.serverAddress,
                                                    port: formData.port,
                                                    transport: 'tcp' as SingboxTransport,
                                                    security: 'none' as SingboxSecurity
                                                }
                                                handleChange('singboxConfig', { ...config, wgPrivateKey: e.target.value })
                                            }}
                                        />
                                    </div>

                                    <div className="form-group">
                                        <label className="form-label">Peer Public Key *</label>
                                        <input
                                            type="text"
                                            className="form-input"
                                            placeholder="Base64 peer public key"
                                            value={formData.singboxConfig?.wgPublicKey || ''}
                                            onChange={e => {
                                                const config = formData.singboxConfig || {
                                                    uuid: '',
                                                    address: formData.serverAddress,
                                                    port: formData.port,
                                                    transport: 'tcp' as SingboxTransport,
                                                    security: 'none' as SingboxSecurity
                                                }
                                                handleChange('singboxConfig', { ...config, wgPublicKey: e.target.value })
                                            }}
                                        />
                                    </div>

                                    <div className="form-group">
                                        <label className="form-label">Local Interface Address (CIDR)</label>
                                        <input
                                            type="text"
                                            className="form-input"
                                            placeholder="172.16.0.2/32, 2606:4700:110::2/128"
                                            value={(formData.singboxConfig?.wgAddress || []).join(', ')}
                                            onChange={e => {
                                                const config = formData.singboxConfig || {
                                                    uuid: '',
                                                    address: formData.serverAddress,
                                                    port: formData.port,
                                                    transport: 'tcp' as SingboxTransport,
                                                    security: 'none' as SingboxSecurity
                                                }
                                                const addrs = e.target.value.split(',').map(s => s.trim()).filter(Boolean)
                                                handleChange('singboxConfig', { ...config, wgAddress: addrs.length ? addrs : undefined })
                                            }}
                                        />
                                    </div>

                                    <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr 1fr', gap: 'var(--spacing-md)' }}>
                                        <div className="form-group">
                                            <label className="form-label">MTU</label>
                                            <input
                                                type="number"
                                                className="form-input"
                                                placeholder="1408"
                                                value={formData.singboxConfig?.wgMtu || ''}
                                                onChange={e => {
                                                    const config = formData.singboxConfig || {
                                                        uuid: '',
                                                        address: formData.serverAddress,
                                                        port: formData.port,
                                                        transport: 'tcp' as SingboxTransport,
                                                        security: 'none' as SingboxSecurity
                                                    }
                                                    handleChange('singboxConfig', { ...config, wgMtu: parseInt(e.target.value, 10) || undefined })
                                                }}
                                            />
                                        </div>
                                        <div className="form-group">
                                            <label className="form-label">Reserved (WARP)</label>
                                            <input
                                                type="text"
                                                className="form-input"
                                                placeholder="12,34,56"
                                                value={(formData.singboxConfig?.wgReserved || []).join(',')}
                                                onChange={e => {
                                                    const config = formData.singboxConfig || {
                                                        uuid: '',
                                                        address: formData.serverAddress,
                                                        port: formData.port,
                                                        transport: 'tcp' as SingboxTransport,
                                                        security: 'none' as SingboxSecurity
                                                    }
                                                    const nums = e.target.value.split(',').map(s => parseInt(s.trim(), 10))
                                                    const valid = nums.length === 3 && nums.every(n => Number.isInteger(n) && n >= 0 && n <= 255)
                                                    handleChange('singboxConfig', { ...config, wgReserved: valid ? nums : undefined })
                                                }}
                                            />
                                        </div>
                                        <div className="form-group">
                                            <label className="form-label">Keepalive (s)</label>
                                            <input
                                                type="number"
                                                className="form-input"
                                                placeholder="25"
                                                value={formData.singboxConfig?.wgKeepalive || ''}
                                                onChange={e => {
                                                    const config = formData.singboxConfig || {
                                                        uuid: '',
                                                        address: formData.serverAddress,
                                                        port: formData.port,
                                                        transport: 'tcp' as SingboxTransport,
                                                        security: 'none' as SingboxSecurity
                                                    }
                                                    handleChange('singboxConfig', { ...config, wgKeepalive: parseInt(e.target.value, 10) || undefined })
                                                }}
                                            />
                                        </div>
                                    </div>
                                </div>
                            )}
                        </div>

                        <div className="modal-footer">
                            <button className="btn btn-secondary" onClick={() => setIsModalOpen(false)}>
                                Cancel
                            </button>
                            <button className="btn btn-primary" onClick={handleSave}>
                                <Check size={18} />
                                {editingProfile ? 'Save Changes' : 'Create Profile'}
                            </button>
                        </div>
                    </div>
                </div>
            )}

            {isSubModalOpen && (
                <div className="modal-overlay" onClick={() => setIsSubModalOpen(false)}>
                    <div className="modal" onClick={e => e.stopPropagation()} style={{ maxWidth: '500px' }}>
                        <div className="modal-header">
                            <h3 className="modal-title">{editingSub ? 'Edit Subscription' : 'Add Subscription'}</h3>
                            <button className="modal-close" onClick={() => setIsSubModalOpen(false)}>
                                <X size={20} />
                            </button>
                        </div>
                        <div className="modal-body">
                            <div className="form-group">
                                <label className="form-label">Name (Optional)</label>
                                <input 
                                    type="text" 
                                    className="form-input" 
                                    value={subFormData.name} 
                                    onChange={e => setSubFormData({...subFormData, name: e.target.value})} 
                                    placeholder="My Subscription"
                                />
                                <div style={{ fontSize: '0.8rem', color: 'var(--text-secondary)', marginTop: '4px' }}>
                                    Leave blank to use the name provided by the server.
                                </div>
                            </div>
                            <div className="form-group">
                                <label className="form-label">URL</label>
                                <input 
                                    type="text" 
                                    className="form-input" 
                                    value={subFormData.url} 
                                    onChange={e => setSubFormData({...subFormData, url: e.target.value})} 
                                    placeholder="https://..."
                                />
                            </div>
                        </div>
                        <div className="modal-footer">
                            <button className="btn btn-secondary" onClick={() => setIsSubModalOpen(false)}>
                                Cancel
                            </button>
                            <button className="btn btn-primary" onClick={handleSaveSub} disabled={isAddingSub || !subFormData.url.trim()}>
                                {isAddingSub ? <RefreshCw size={18} className="spin-animation" /> : <Check size={18} />}
                                {editingSub ? 'Save Changes' : 'Add Subscription'}
                            </button>
                        </div>
                    </div>
                </div>
            )}
            {qrModal && (
                <QrModal title={qrModal.title} value={qrModal.value} onClose={() => setQrModal(null)} />
            )}
        </div>
    )
}
