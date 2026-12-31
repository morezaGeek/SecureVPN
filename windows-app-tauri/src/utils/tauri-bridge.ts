import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { open, save } from '@tauri-apps/plugin-dialog'
import { readTextFile, writeTextFile } from '@tauri-apps/plugin-fs'
import type { ElectronAPI } from '../types/electron'

function subscription<T>(event: string, callback: (payload: T) => void): () => void {
    let disposed = false
    let unlisten: (() => void) | undefined
    void listen<T>(event, value => { if (!disposed) callback(value.payload) }).then(stop => {
        if (disposed) stop()
        else unlisten = stop
    })
    return () => { disposed = true; unlisten?.() }
}

export function setupTauriBridge() {
    const appWindow = getCurrentWindow()

    const tauriAPI: ElectronAPI = {
        checkUpdate: () => invoke('app_check_update'),
        installUpdate: () => invoke('app_install_update'),
        onUpdateProgress: (callback) => listen('app:updateProgress', event => callback(event.payload as import('../types/electron').UpdateProgress)),
        checkCoreUpdates: () => invoke('core_check_updates'),
        installCoreUpdate: (core) => invoke('core_install_update', { core }),
        onCoreUpdateProgress: (callback) => listen('core:updateProgress', event => callback(event.payload as import('../types/electron').CoreUpdateProgress)),
        getRulesStatus: () => invoke('rules_get_status'),
        checkRulesUpdates: () => invoke('rules_check_updates'),
        installRulesUpdate: () => invoke('rules_install_update'),
        onRulesUpdateProgress: (callback) => listen('rules:updateProgress', event => callback(event.payload as import('../types/electron').RulesUpdateProgress)),
        minimize: async () => {
            try {
                await invoke('app_minimize')
            } catch (err) {
                console.error('Minimize error:', err)
            }
        },
        setMinimizeToTrayOnly: async (enabled: boolean) => {
            try {
                await invoke('app_set_minimize_to_tray_only', { enabled })
            } catch (err) {
                console.error('Set minimize-to-tray-only error:', err)
            }
        },
        maximize: async () => {
            try {
                await invoke('app_maximize')
            } catch (err) {
                console.error('Maximize error:', err)
            }
        },
        close: async () => {
            try {
                await invoke('app_close')
            } catch (err) {
                console.error('Close error:', err)
            }
        },
        getAutostart: async () => {
            return await invoke('app_get_autostart')
        },
        setAutostart: async (enabled: boolean) => {
            return await invoke('app_set_autostart', { enabled })
        },
        getVpnState: async () => {
            return await invoke('vpn_get_state')
        },
        getCoreVersions: async () => {
            return await invoke('vpn_get_core_versions')
        },
        connect: async (profile: any) => {
            return await invoke('vpn_connect', { profile })
        },
        disconnect: async () => {
            return await invoke('vpn_disconnect')
        },
        setSmartFailover: async (enabled: boolean) => {
            await invoke('vpn_set_smart_failover', { enabled })
        },
        probeFailoverCandidates: async (candidates: any[]) => {
            return await invoke('vpn_probe_failover_candidates', { candidates })
        },
        onFailoverTriggered: (callback) => {
            return subscription('vpn:failoverTriggered', callback)
        },
        fetchOpenConnectGroups: async (serverAddress: string, port: number, skipCertificateVerification?: boolean) => {
            return await invoke('openconnect_fetch_groups', {
                serverAddress,
                port,
                skipCertificateVerification: skipCertificateVerification ?? true
            })
        },
        isElevated: async () => {
            return await invoke('vpn_is_elevated')
        },
        testLatency: async () => {
            return await invoke('singbox_test_latency')
        },
        testServerPing: async () => {
            return await invoke('singbox_test_server_ping')
        },
        tcpPing: async (host: string, port: number) => {
            return await invoke('tcp_ping', { host, port })
        },
        httpPing: async (host: string, port: number, tls?: boolean, sni?: string) => {
            return await invoke('http_ping', { host, port, tls, sni })
        },
        testProfileRealDelay: async (profile: any, testUrl?: string, requestId?: string) => {
            return await invoke('singbox_test_profile_real_delay', { profile, testUrl, requestId })
        },
        cancelPingTests: async () => { await invoke('cancel_ping_tests') },
        batchRealDelay: async (profiles: any[], testUrl?: string, requestId?: string) => {
            return await invoke('singbox_batch_real_delay', { profiles, testUrl, requestId })
        },
        showSaveDialog: async (options: any) => {
            try {
                const filePath = await save({
                    title: options.title,
                    defaultPath: options.defaultPath,
                    filters: options.filters
                })
                return { canceled: !filePath, filePath: filePath || undefined }
            } catch {
                return { canceled: true }
            }
        },
        showOpenDialog: async (options: any) => {
            try {
                const selected = await open({
                    title: options.title,
                    multiple: false,
                    directory: false,
                    filters: options.filters
                })
                if (selected && typeof selected === 'string') {
                    return { canceled: false, filePaths: [selected] }
                }
                return { canceled: true }
            } catch {
                return { canceled: true }
            }
        },
        writeFile: async (filePath: string, content: string) => {
            try {
                await writeTextFile(filePath, content)
                return { success: true }
            } catch (err: any) {
                return { success: false, error: String(err) }
            }
        },
        readFile: async (filePath: string) => {
            try {
                const content = await readTextFile(filePath)
                return { success: true, content }
            } catch (err: any) {
                return { success: false, error: String(err) }
            }
        },
        fetchSubscription: async (url: string) => {
            return await invoke('subscription_fetch', { url })
        },
        fetchOriginalIp: async () => {
            try {
                const ip = await invoke('fetch_original_ip') as string;
                return ip;
            } catch (e) {
                return '';
            }
        },
        listRunningApps: async () => {
            try {
                return await invoke('list_running_apps') as string[]
            } catch {
                return []
            }
        },
        getLocalLanIps: async () => {
            try {
                return await invoke('get_local_lan_ips') as string[]
            } catch {
                return []
            }
        },
        getHotspotStatus: async () => {
            return await invoke('hotspot_get_status')
        },
        listHotspotAdapters: async () => {
            return await invoke('hotspot_list_adapters')
        },
        checkHotspotPrerequisites: async () => {
            return await invoke('hotspot_check_prerequisites')
        },
        startHotspot: async (config) => {
            return await invoke('hotspot_start', { config })
        },
        stopHotspot: async () => {
            return await invoke('hotspot_stop')
        },
        onHotspotStatusChanged: (callback) => {
            return subscription('hotspot:statusChanged', callback)
        },
        getHotspotDiagnosticsStatus: async () => {
            return await invoke('hotspot_get_diagnostics_status')
        },
        setHotspotDiagnosticsEnabled: async (enabled: boolean) => {
            return await invoke('hotspot_set_diagnostics_enabled', { enabled })
        },
        exportHotspotDiagnosticsLog: async (destPath: string) => {
            return await invoke('hotspot_export_diagnostics_log', { destPath })
        },
        openHotspotDiagnosticsFolder: async () => {
            await invoke('hotspot_open_diagnostics_folder')
        },
        getUsageHistory: async () => {
            return await invoke('usage_get_history')
        },
        clearUsageHistory: async () => {
            await invoke('usage_clear_history')
        },
        onVpnStateChanged: (callback: (state: any) => void) => {
            return subscription('vpn:stateChanged', callback)
        },
        onVpnLog: (callback: (log: any) => void) => {
            listen('vpn:log', (event: any) => callback(event.payload))
        },
        onPingResult: (callback: (result: any) => void) => {
            listen('vpn:pingResult', (event: any) => callback(event.payload))
        },
        onTrayConnect: (callback: () => void) => {
            listen('tray:connect', () => callback())
        },
        onTrayDisconnect: (callback: () => void) => {
            listen('tray:disconnect', () => callback())
        },
        onTraySelectProfile: (callback: (profileId: string) => void) => {
            listen('tray:selectProfile', (event: any) => callback(event.payload))
        },
        updateTrayMenu: async (profiles: any[], isConnected: boolean, currentProfileId?: string) => {
            try {
                await invoke('tray_update_menu', { profiles, isConnected, currentProfileId })
            } catch (err) {
                console.error('Update tray menu error:', err)
            }
        },
        openExternal: async (url: string) => {
            try {
                await invoke('open_external_url', { url })
            } catch {
                window.open(url, '_blank')
            }
        }
    }

    ;(window as any).electronAPI = tauriAPI
    console.log('[TauriBridge] Initialized and mapped to window.electronAPI')
}
