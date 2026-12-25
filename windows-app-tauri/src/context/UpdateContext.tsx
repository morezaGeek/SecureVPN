import { createContext, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from 'react'
import type {
    CoreId,
    CoreUpdatePhase,
    CoreUpdateProgress,
    CoreUpdatesReport,
    RulesStatusReport,
    RulesUpdateProgress,
    UpdateInfo,
    UpdateProgress
} from '../types/electron'

type Phase = 'idle' | 'downloading' | 'installing'
type CorePhaseState = 'idle' | CoreUpdatePhase

interface CoreVersions {
    singbox: string | null
    xray: string | null
}

interface Updates {
    available: UpdateInfo | null
    checking: boolean
    checked: boolean
    phase: Phase
    percent: number
    error: string
    check: (silent?: boolean) => Promise<void>
    install: () => Promise<void>

    coreVersions: CoreVersions
    coreReport: CoreUpdatesReport | null
    coreChecking: boolean
    coreChecked: boolean
    coreInstalling: CoreId | null
    corePhase: CorePhaseState
    corePercent: number
    coreError: string
    coreNotice: string
    coreUpdatesAvailableCount: number
    refreshCoreVersions: () => Promise<void>
    checkCoreUpdates: (silent?: boolean) => Promise<void>
    installCoreUpdate: (core: CoreId) => Promise<void>

    rulesReport: RulesStatusReport | null
    rulesChecking: boolean
    rulesChecked: boolean
    rulesInstalling: boolean
    rulesProgress: RulesUpdateProgress | null
    rulesError: string
    rulesNotice: string
    checkRulesUpdates: (silent?: boolean) => Promise<void>
    installRulesUpdate: () => Promise<void>
}

const Context = createContext<Updates | null>(null)

export function UpdateProvider({ children }: { children: ReactNode }) {
    const [available, setAvailable] = useState<UpdateInfo | null>(null)
    const [checking, setChecking] = useState(false)
    const [checked, setChecked] = useState(false)
    const [phase, setPhase] = useState<Phase>('idle')
    const [percent, setPercent] = useState(0)
    const [error, setError] = useState('')
    const checkingRef = useRef(false)
    const installingRef = useRef(false)
    const lastCheck = useRef(0)

    const [coreVersions, setCoreVersions] = useState<CoreVersions>({ singbox: null, xray: null })
    const [coreReport, setCoreReport] = useState<CoreUpdatesReport | null>(null)
    const [coreChecking, setCoreChecking] = useState(false)
    const [coreChecked, setCoreChecked] = useState(false)
    const [coreInstalling, setCoreInstalling] = useState<CoreId | null>(null)
    const [corePhase, setCorePhase] = useState<CorePhaseState>('idle')
    const [corePercent, setCorePercent] = useState(0)
    const [coreError, setCoreError] = useState('')
    const [coreNotice, setCoreNotice] = useState('')
    const coreCheckingRef = useRef(false)
    const coreInstallingRef = useRef(false)
    const lastCoreCheck = useRef(0)

    const [rulesReport, setRulesReport] = useState<RulesStatusReport | null>(null)
    const [rulesChecking, setRulesChecking] = useState(false)
    const [rulesChecked, setRulesChecked] = useState(false)
    const [rulesInstalling, setRulesInstalling] = useState(false)
    const [rulesProgress, setRulesProgress] = useState<RulesUpdateProgress | null>(null)
    const [rulesError, setRulesError] = useState('')
    const [rulesNotice, setRulesNotice] = useState('')
    const rulesCheckingRef = useRef(false)
    const rulesInstallingRef = useRef(false)
    const lastRulesCheck = useRef(0)

    const refreshRulesStatus = useCallback(async () => {
        const api = window.electronAPI
        if (!api?.getRulesStatus) return
        try {
            const status = await api.getRulesStatus()
            if (status) {
                setRulesReport(prev => prev ? { ...prev, ...status, latestVersion: prev.latestVersion, latestUpdatedAt: prev.latestUpdatedAt, updateAvailable: prev.updateAvailable } : status)
            }
        } catch {
            // Keep previously loaded status
        }
    }, [])

    const checkRulesUpdates = useCallback(async (silent = false) => {
        const api = window.electronAPI
        if (!api?.checkRulesUpdates || rulesCheckingRef.current || rulesInstallingRef.current) return
        rulesCheckingRef.current = true
        lastRulesCheck.current = Date.now()
        setRulesChecking(true)
        if (!silent) {
            setRulesError('')
            setRulesNotice('')
        }
        try {
            const report = await api.checkRulesUpdates()
            setRulesReport(report)
            setRulesChecked(true)
            if (report.error && !silent) {
                setRulesError(report.error)
            } else {
                setRulesError('')
            }
        } catch (err) {
            if (!silent) setRulesError(String(err))
        } finally {
            rulesCheckingRef.current = false
            setRulesChecking(false)
        }
    }, [])

    const installRulesUpdate = useCallback(async () => {
        const api = window.electronAPI
        if (!api?.installRulesUpdate || rulesInstallingRef.current) return
        rulesInstallingRef.current = true
        setRulesInstalling(true)
        setRulesProgress({ completed: 0, total: 18, currentFile: 'Preparing…', phase: 'downloading' })
        setRulesError('')
        setRulesNotice('')
        let unlisten: (() => void) | undefined
        try {
            unlisten = await api.onRulesUpdateProgress?.((progress: RulesUpdateProgress) => {
                setRulesProgress(progress)
            })
            const result = await api.installRulesUpdate()
            setRulesReport(prev => ({
                currentVersion: result.version,
                currentUpdatedAt: result.updatedAt,
                latestVersion: result.version,
                latestUpdatedAt: result.updatedAt,
                updateAvailable: false,
                rulesCount: result.fileCount,
                source: prev?.source || 'chocolate4u/Iran-sing-box-rules',
                usingUpdatedRules: true,
                error: null,
                checkedAt: Date.now()
            }))
            setRulesChecked(true)
            const kb = Math.max(1, Math.round(result.totalBytes / 1024))
            setRulesNotice(`Routing & security rules updated to ${result.version} (${result.fileCount} rule-sets, ${kb} KB). Reconnect VPN to apply.`)
        } catch (err) {
            setRulesError(String(err))
        } finally {
            unlisten?.()
            setRulesInstalling(false)
            setRulesProgress(null)
            rulesInstallingRef.current = false
        }
    }, [])

    const refreshCoreVersions = useCallback(async () => {
        const api = window.electronAPI
        if (!api?.getCoreVersions) return
        try {
            const versions = await api.getCoreVersions()
            if (versions) setCoreVersions(versions)
        } catch {
            // Keep previously known versions
        }
    }, [])

    const check = useCallback(async (silent = false) => {
        const api = window.electronAPI
        if (!api?.checkUpdate || checkingRef.current || installingRef.current) return
        checkingRef.current = true
        lastCheck.current = Date.now()
        setChecking(true)
        if (!silent) setError('')
        try {
            setAvailable(await api.checkUpdate())
            setChecked(true)
            setError('')
        } catch (err) {
            if (!silent) setError(String(err))
        } finally {
            checkingRef.current = false
            setChecking(false)
        }
    }, [])

    const install = useCallback(async () => {
        const api = window.electronAPI
        if (!api?.installUpdate || installingRef.current) return
        installingRef.current = true
        setPhase('downloading')
        setPercent(0)
        setError('')
        let unlisten: (() => void) | undefined
        try {
            // Subscribe before downloading so that early progress isn't missed.
            unlisten = await api.onUpdateProgress?.((progress: UpdateProgress) => {
                setPhase(progress.phase)
                setPercent(progress.total > 0 ? Math.min(100, Math.floor(progress.downloaded * 100 / progress.total)) : 0)
            })
            await api.installUpdate()
            setPhase('installing')
        } catch (err) {
            setError(String(err))
            setPhase('idle')
        } finally {
            unlisten?.()
            installingRef.current = false
        }
    }, [])

    const checkCoreUpdates = useCallback(async (silent = false) => {
        const api = window.electronAPI
        if (!api?.checkCoreUpdates || coreCheckingRef.current || coreInstallingRef.current) return
        coreCheckingRef.current = true
        lastCoreCheck.current = Date.now()
        setCoreChecking(true)
        if (!silent) {
            setCoreError('')
            setCoreNotice('')
        }
        try {
            const report = await api.checkCoreUpdates()
            setCoreReport(report)
            setCoreVersions(prev => ({
                singbox: report.singbox.currentVersion ?? prev.singbox,
                xray: report.xray.currentVersion ?? prev.xray
            }))
            setCoreChecked(true)
            setCoreError('')
        } catch (err) {
            if (!silent) setCoreError(String(err))
        } finally {
            coreCheckingRef.current = false
            setCoreChecking(false)
        }
    }, [])

    const installCoreUpdate = useCallback(async (core: CoreId) => {
        const api = window.electronAPI
        if (!api?.installCoreUpdate || coreInstallingRef.current || installingRef.current) return
        coreInstallingRef.current = true
        setCoreInstalling(core)
        setCorePhase('downloading')
        setCorePercent(0)
        setCoreError('')
        setCoreNotice('')
        let unlisten: (() => void) | undefined
        try {
            unlisten = await api.onCoreUpdateProgress?.((progress: CoreUpdateProgress) => {
                if (progress.core !== core) return
                setCorePhase(progress.phase)
                setCorePercent(progress.total > 0 ? Math.min(100, Math.floor(progress.downloaded * 100 / progress.total)) : 0)
            })
            const result = await api.installCoreUpdate(core)
            setCoreVersions(prev => ({
                ...prev,
                [core]: result.version
            }))
            setCoreReport(prev => {
                if (!prev) return prev
                const prevItem = prev[core]
                return {
                    ...prev,
                    [core]: {
                        ...prevItem,
                        currentVersion: result.version,
                        latestVersion: result.version,
                        updateAvailable: false,
                        error: null
                    }
                }
            })
            setCoreChecked(true)
            const label = core === 'singbox' ? 'sing-box' : 'Xray-core'
            setCoreNotice(
                result.disconnectedVpn
                    ? `${label} updated to ${result.version}. Reconnect VPN to use the new core.`
                    : `${label} updated to ${result.version}.`
            )
            void refreshCoreVersions()
        } catch (err) {
            setCoreError(String(err))
        } finally {
            unlisten?.()
            setCoreInstalling(null)
            setCorePhase('idle')
            setCorePercent(0)
            coreInstallingRef.current = false
        }
    }, [refreshCoreVersions])

    useEffect(() => {
        void refreshCoreVersions()
        void refreshRulesStatus()
        void check(true)
        void checkCoreUpdates(true)
        void checkRulesUpdates(true)
        const timer = window.setInterval(() => {
            void check(true)
            void checkCoreUpdates(true)
            void checkRulesUpdates(true)
        }, 6 * 60 * 60 * 1000)
        const onFocus = () => {
            const now = Date.now()
            if (now - lastCheck.current > 60 * 60 * 1000) void check(true)
            if (now - lastCoreCheck.current > 60 * 60 * 1000) void checkCoreUpdates(true)
            if (now - lastRulesCheck.current > 6 * 60 * 60 * 1000) void checkRulesUpdates(true)
        }
        window.addEventListener('focus', onFocus)
        return () => {
            window.clearInterval(timer)
            window.removeEventListener('focus', onFocus)
        }
    }, [check, checkCoreUpdates, checkRulesUpdates, refreshCoreVersions, refreshRulesStatus])

    const coreUpdatesAvailableCount =
        (coreReport?.singbox.updateAvailable ? 1 : 0) +
        (coreReport?.xray.updateAvailable ? 1 : 0)

    return (
        <Context.Provider
            value={{
                available,
                checking,
                checked,
                phase,
                percent,
                error,
                check,
                install,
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
                refreshCoreVersions,
                checkCoreUpdates,
                installCoreUpdate,
                rulesReport,
                rulesChecking,
                rulesChecked,
                rulesInstalling,
                rulesProgress,
                rulesError,
                rulesNotice,
                checkRulesUpdates,
                installRulesUpdate
            }}
        >
            {children}
        </Context.Provider>
    )
}

export function useUpdates() {
    const value = useContext(Context)
    if (!value) throw new Error('UpdateProvider is required')
    return value
}
