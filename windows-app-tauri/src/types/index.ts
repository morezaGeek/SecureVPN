// VPN Protocol types
export type VpnProtocol =
    | 'openconnect'
    | 'openvpn'
    | 'ikev2'
    | 'vless'
    | 'vmess'
    | 'trojan'
    | 'shadowsocks'
    | 'hysteria2'
    | 'tuic'
    | 'anytls'
    | 'wireguard'

export const PROTOCOL_INFO: Record<VpnProtocol, { displayName: string; description: string }> = {
    openconnect: { displayName: 'OpenConnect', description: 'Cisco AnyConnect compatible' },
    openvpn: { displayName: 'OpenVPN', description: 'OpenVPN SSL/TLS (.ovpn profile)' },
    ikev2: { displayName: 'IKEv2', description: 'Native OS IKEv2 / IPsec VPN' },
    vless: { displayName: 'VLESS', description: 'Lightweight V2Ray protocol' },
    vmess: { displayName: 'VMess', description: 'V2Ray main protocol' },
    trojan: { displayName: 'Trojan', description: 'Trojan-GFW protocol' },
    shadowsocks: { displayName: 'Shadowsocks', description: 'Secure SOCKS5 proxy' },
    hysteria2: { displayName: 'Hysteria2', description: 'Hysteria v2 QUIC protocol' },
    tuic: { displayName: 'TUIC v5', description: 'Low-latency QUIC v5 proxy' },
    anytls: { displayName: 'AnyTLS', description: 'Anti-DPI TLS padding proxy' },
    wireguard: { displayName: 'WireGuard', description: 'Modern high-speed VPN / WARP' }
}

// sing-box transport types
export type SingboxTransport = 'tcp' | 'ws' | 'grpc' | 'httpupgrade' | 'xhttp'
export type SingboxSecurity = 'none' | 'tls' | 'reality'
export type VpnCorePreference = 'auto' | 'singbox' | 'xray'
export type ConnectionMode = 'vpn' | 'proxy'

// sing-box specific profile configuration
export interface SingboxProfile {
    uuid: string                    // VLESS/VMess UUID or Trojan/SS password
    address: string
    port: number
    encryption?: string             // VLESS: "none" or the original encryption key; VMess: cipher
    transport: SingboxTransport
    security: SingboxSecurity
    // Optional legacy imported TLS/REALITY metadata used for the protocol badge.
    tls?: unknown
    reality?: unknown
    tunStack?: 'mixed' | 'gvisor' | 'system'

    // TLS options
    ech?: string                   // ECH query domain + resolver from the share link
    sni?: string
    fingerprint?: string            // "chrome", "firefox", "safari", etc.
    alpn?: string[]
    allowInsecure?: boolean

    // Transport options
    path?: string                   // WebSocket/gRPC path
    host?: string                   // HTTP Host header
    serviceName?: string            // gRPC service name
    mode?: string                   // xhttp mode: "auto", "stream-one", "stream-up", "packet-up"
    extra?: Record<string, unknown> // Original XHTTP share-link extras; retain for export/refresh

    // Shadowsocks specific
    method?: string                 // Cipher method: "aes-256-gcm", "chacha20-ietf-poly1305", etc.

    // Hysteria2 specific
    hysteriaObfs?: string
    hysteriaObfsPassword?: string
    hysteriaObfsMinPacketSize?: number
    hysteriaObfsMaxPacketSize?: number
    hysteriaMport?: string
    hysteriaPinSha256?: string

    // TUIC v5 specific
    tuicPassword?: string
    congestionControl?: string
    udpRelayMode?: string
    zeroRttHandshake?: boolean
    heartbeat?: string

    // AnyTLS specific
    idleSessionCheckInterval?: string
    idleSessionTimeout?: string
    minIdleSession?: number

    // WireGuard / WARP specific
    wgPrivateKey?: string
    wgPublicKey?: string
    wgPresharedKey?: string
    wgAddress?: string[]
    wgMtu?: number
    wgReserved?: number[]
    wgKeepalive?: number

    // Reality specific  
    publicKey?: string
    shortId?: string
    spiderX?: string
    flow?: string

    // Iran IP bypass - routes Iranian IPs directly (not through tunnel)
    bypassIranRoutes?: boolean
    blockAds?: boolean
    blockMalware?: boolean

    // Custom bypass domains and IPs
    bypassDomains?: string[]
    bypassIps?: string[]
}

export interface OpenVpnConfig {
    ovpnContent: string
    keyPassphrase?: string
    remoteHost?: string
    remotePort?: number
    proto?: 'udp' | 'tcp' | string
    dataCiphers?: string
    requiresAuth?: boolean
    routeNopull?: boolean
}

// Connection state
export type ConnectionState = 'disconnected' | 'connecting' | 'connected' | 'disconnecting' | 'error'

// Authentication type
export type AuthType = 'password' | 'certificate' | 'both'

export interface OpenConnectAuthGroup {
    value: string
    label: string
    selected?: boolean
}

export interface OpenConnectGroupPrompt {
    profile: VpnProfile
    groups: OpenConnectAuthGroup[]
    promptMessage?: string
    initialGroupValue: string
}

// VPN Profile
export interface VpnProfile {
    id: string
    name: string
    serverAddress: string
    protocol: VpnProtocol
    port: number
    username: string
    password: string
    authType: AuthType
    subscriptionId?: string

    // Optional certificate
    certificatePath?: string
    caCertificatePath?: string
    skipCertificateVerification: boolean

    // OpenConnect specific
    openConnectGroup?: string
    openConnectGroupLabel?: string
    disableDtls: boolean
    mtu?: number
    dtlsCiphers?: string
    preferWintun: boolean
    bypassIranRoutes?: boolean        // Route Iranian IPs directly (bypass VPN tunnel)

    // IKEv2 specific
    ikev2AuthType?: 'eap' | 'psk'
    ikev2RemoteId?: string

    // OpenVPN specific (.ovpn inline profile)
    openvpnConfig?: OpenVpnConfig

    // sing-box specific (for VLESS, VMess, Trojan, Shadowsocks)
    singboxConfig?: SingboxProfile
    // Local XHTTP mode choice; kept outside singboxConfig so subscription refreshes preserve it.
    xhttpModeOverride?: XhttpMode

    // Server location
    countryCode?: string

    // Metadata
    isDefault: boolean
    lastConnected?: number
    createdAt: number
    ping?: number
    pingMode?: 'tcp' | 'http' | 'real'
    realDelay?: number
}

// Connection statistics
export interface ConnectionStats {
    uploadSpeed: number
    downloadSpeed: number
    totalUploaded: number
    totalDownloaded: number
    connectedTime: number
    privateIp: string
    publicIp: string
    countryCode?: string
    countryName?: string
    mtu: number
    transportProtocol?: 'TCP' | 'UDP/DTLS'
    activeCore?: string
    connectionMode?: ConnectionMode
}

// Connection info
export interface FailoverNotice {
    fromProfileId: string
    fromProfileName: string
    toProfileId: string
    toProfileName: string
    reason: string
    latencyMs?: number
    timestamp: number
}

export interface VpnConnectionInfo {
    status: ConnectionState
    profile: VpnProfile | null
    stats: ConnectionStats
    errorMessage?: string
}

// Log entry
export interface ConnectionLog {
    id: string
    profileId: string
    profileName: string
    timestamp: number
    level: 'info' | 'warning' | 'error' | 'debug' | 'success'
    message: string
}

// VPN Subscription
export interface VpnSubscription {
    id: string
    name: string
    url: string
    upload: number
    download: number
    total: number
    expire: number // 0 means no expiration
    lastUpdated: number
    createdAt: number
}

// App settings
export interface AppSettings {
    startWithWindows: boolean
    autoConnect?: boolean
    autoFailover?: boolean
    tlsFragment?: boolean
    tlsFragmentPackets?: string
    tlsFragmentLength?: string
    tlsFragmentInterval?: string
    tlsFragmentFallbackDelay?: string
    tlsRecordFragment?: boolean
    chainProxyProfileId?: string
    minimizeToTray: boolean
    minimizeToTrayOnly?: boolean
    bufferSize: number
    tcpNoDelay: boolean
    mtuSize: number
    theme: 'dark' | 'light'
    notifications: boolean
    tunStack: 'mixed' | 'gvisor' | 'system'
    bypassPrivateIps?: boolean
    bypassIranRoutes?: boolean
    blockAds?: boolean
    blockMalware?: boolean
    killSwitch?: boolean
    allowLan?: boolean
    lanProxyPort?: number
    hotspotSsid?: string
    hotspotPassword?: string
    hotspotBand?: 'auto' | '2.4' | '5'
    hotspotAdapterId?: string
    hotspotAutoStart?: boolean
    hotspotDiagnostics?: boolean
    splitTunnelMode?: 'off' | 'exclude' | 'include'
    splitTunnelApps?: string[]
    bypassDomains?: string[]
    bypassIps?: string[]
    tunnelDnsUrl: string
    tunnelDnsFakeIp: boolean
    preferIpv6: boolean
    openConnectServerDns: boolean
    forceXhttpStreamUp: boolean
    vpnCore: VpnCorePreference
    connectionMode: ConnectionMode
}

export const DEFAULT_TUNNEL_DNS_URL = 'https://8.8.8.8/dns-query'

export const XHTTP_MODES = ['auto', 'packet-up', 'stream-up', 'stream-one'] as const
export type XhttpMode = typeof XHTTP_MODES[number]

function asXhttpMode(value: unknown): XhttpMode | undefined {
    return XHTTP_MODES.find(mode => mode === value)
}

/** Mode the server's share link asks for; missing or unknown values mean "auto". */
export function linkXhttpMode(config?: SingboxProfile): XhttpMode {
    return asXhttpMode(config?.mode) ?? asXhttpMode(config?.extra?.mode) ?? 'auto'
}

/**
 * XHTTP mode used to connect. A profile override wins; otherwise an explicit server mode
 * is respected. "auto" means packet-up on TLS/CDN paths, which is slow for interactive
 * apps, so the app setting can turn it into stream-up.
 */
export function effectiveXhttpMode(profile: VpnProfile, forceStreamUp: boolean): XhttpMode | undefined {
    if (profile.singboxConfig?.transport !== 'xhttp') return undefined
    const override = asXhttpMode(profile.xhttpModeOverride)
    if (override) return override
    const server = linkXhttpMode(profile.singboxConfig)
    return server === 'auto' && forceStreamUp ? 'stream-up' : server
}

export function withEffectiveXhttpMode(profile: VpnProfile, forceStreamUp: boolean): VpnProfile {
    const mode = effectiveXhttpMode(profile, forceStreamUp)
    return mode && profile.singboxConfig ? { ...profile, singboxConfig: { ...profile.singboxConfig, mode } } : profile
}

// Create default profile
export function createDefaultProfile(): VpnProfile {
    return {
        id: crypto.randomUUID(),
        name: '',
        serverAddress: '',
        protocol: 'openconnect',
        port: 443,
        username: '',
        password: '',
        authType: 'password',
        skipCertificateVerification: true,
        disableDtls: false,
        preferWintun: true,
        isDefault: false,
        createdAt: Date.now()
    }
}

// Create default settings
export function createDefaultSettings(): AppSettings {
    return {
        startWithWindows: false,
        autoConnect: false,
        autoFailover: false,
        tlsFragment: false,
        tlsFragmentPackets: 'tlshello',
        tlsFragmentLength: '10-50',
        tlsFragmentInterval: '10-20',
        tlsFragmentFallbackDelay: '500ms',
        tlsRecordFragment: false,
        chainProxyProfileId: '',
        minimizeToTray: false,
        minimizeToTrayOnly: false,
        bufferSize: 2097152, // 2MB
        tcpNoDelay: true,
        mtuSize: 1400,
        theme: 'dark',
        notifications: true,
        tunStack: 'system',
        bypassPrivateIps: true,
        bypassIranRoutes: true,
        blockAds: false,
        blockMalware: false,
        killSwitch: false,
        allowLan: false,
        lanProxyPort: 10808,
        hotspotSsid: 'SecureVPN-Hotspot',
        hotspotPassword: '',
        hotspotBand: 'auto',
        hotspotAdapterId: '',
        hotspotAutoStart: false,
        hotspotDiagnostics: false,
        splitTunnelMode: 'off',
        splitTunnelApps: [],
        bypassDomains: [],
        bypassIps: [],
        tunnelDnsUrl: DEFAULT_TUNNEL_DNS_URL,
        tunnelDnsFakeIp: false,
        preferIpv6: false,
        openConnectServerDns: false,
        forceXhttpStreamUp: true,
        vpnCore: 'auto',
        connectionMode: 'vpn'
    }
}

// Generate a readable random WPA2/WPA3 hotspot password (8-63 chars)
export function generateHotspotPassword(length = 10): string {
    const alphabet = 'ABCDEFGHJKLMNPQRSTUVWXYZabcdefghjkmnpqrstuvwxyz23456789'
    const bytes = new Uint8Array(length)
    crypto.getRandomValues(bytes)
    let out = ''
    for (let i = 0; i < length; i++) {
        out += alphabet[bytes[i] % alphabet.length]
    }
    return out
}

// Format bytes
export function formatBytes(bytes: number): string {
    if (bytes === 0) return '0 B'
    const k = 1024
    const sizes = ['B', 'KB', 'MB', 'GB', 'TB']
    const i = Math.floor(Math.log(bytes) / Math.log(k))
    return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i]
}

// Format duration
export function formatDuration(ms: number): string {
    const seconds = Math.floor(ms / 1000)
    const hours = Math.floor(seconds / 3600)
    const minutes = Math.floor((seconds % 3600) / 60)
    const secs = seconds % 60

    if (hours > 0) {
        return `${hours}:${minutes.toString().padStart(2, '0')}:${secs.toString().padStart(2, '0')}`
    }
    return `${minutes}:${secs.toString().padStart(2, '0')}`
}

// Format bits (for speed display - matches ISP advertised speeds like Mbps)
export function formatBits(bytesPerSecond: number): string {
    const bitsPerSecond = bytesPerSecond * 8
    if (bitsPerSecond === 0) return '0 b'
    const k = 1000 // Use 1000 for bits (not 1024) as is standard for network speeds
    const sizes = ['b', 'Kb', 'Mb', 'Gb', 'Tb']
    const i = Math.floor(Math.log(bitsPerSecond) / Math.log(k))
    return Math.round(bitsPerSecond / Math.pow(k, i)) + ' ' + sizes[i]
}
