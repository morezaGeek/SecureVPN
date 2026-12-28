// Link & multi-format subscription parser utility for Secure VPN
// Supports:
// - Share URIs: vless://, vmess://, trojan://, ss://, hysteria2://, hy2://, tuic://, anytls://, wireguard://, wg://
// - WireGuard .conf ([Interface] / [Peer] INI)
// - sing-box JSON configs (outbounds + endpoints)
// - Clash / Clash.Meta / Mihomo YAML subscriptions (proxies:)
// - Base64-encoded payloads of any of the above

import { VpnProtocol, SingboxProfile, SingboxTransport, SingboxSecurity, OpenVpnConfig } from '../types'

export interface ParsedLink {
    protocol: VpnProtocol
    name: string
    config: SingboxProfile
    username?: string
    password?: string
    ikev2AuthType?: 'eap' | 'psk'
    ikev2RemoteId?: string
    openvpnConfig?: OpenVpnConfig
}

const SUPPORTED_URI_RE = /^(vless|vmess|trojan|ss|hysteria2|hy2|tuic|anytls|wireguard|wg|ikev2|openvpn):\/\//i

function encodeBase64Text(text: string): string {
    return btoa(Array.from(new TextEncoder().encode(text), byte => String.fromCharCode(byte)).join(''))
}

function decodeBase64Text(value: string): string {
    const clean = value.trim().replace(/\s+/g, '').replace(/-/g, '+').replace(/_/g, '/')
    const padded = clean.length % 4 === 0 ? clean : clean + '='.repeat(4 - (clean.length % 4))
    const raw = atob(padded)
    try {
        return new TextDecoder('utf-8', { fatal: true }).decode(Uint8Array.from(raw, char => char.charCodeAt(0)))
    } catch {
        return raw // Older builds used Latin-1 for Base64 text.
    }
}

function decodeBase64Bytes(value: string): number[] | null {
    try {
        const clean = value.trim().replace(/\s+/g, '').replace(/-/g, '+').replace(/_/g, '/')
        const padded = clean.length % 4 === 0 ? clean : clean + '='.repeat(4 - (clean.length % 4))
        const raw = atob(padded)
        return Array.from(raw, char => char.charCodeAt(0))
    } catch {
        return null
    }
}

function safeDecodeURIComponent(value: string): string {
    try {
        return decodeURIComponent(value)
    } catch {
        return value
    }
}

function parseBoolParam(value: string | null | undefined): boolean {
    if (!value) return false
    const v = value.trim().toLowerCase()
    return v === '1' || v === 'true' || v === 'yes'
}

function parseAlpnList(value: unknown): string[] | undefined {
    if (Array.isArray(value)) {
        const items = value.map(v => String(v).trim()).filter(Boolean)
        return items.length ? items : undefined
    }
    if (typeof value === 'string' && value.trim()) {
        const items = value.split(',').map(v => v.trim()).filter(Boolean)
        return items.length ? items : undefined
    }
    return undefined
}

function parseWireGuardReserved(value: unknown): number[] | undefined {
    if (Array.isArray(value)) {
        const nums = value.map(v => Number(v))
        if (nums.length === 3 && nums.every(n => Number.isInteger(n) && n >= 0 && n <= 255)) {
            return nums
        }
        return undefined
    }
    if (typeof value === 'string') {
        const trimmed = value.trim()
        if (!trimmed) return undefined
        if (trimmed.includes(',')) {
            const nums = trimmed.split(',').map(s => parseInt(s.trim(), 10))
            if (nums.length === 3 && nums.every(n => Number.isInteger(n) && n >= 0 && n <= 255)) {
                return nums
            }
            return undefined
        }
        const bytes = decodeBase64Bytes(trimmed)
        if (bytes && bytes.length === 3) return bytes
    }
    return undefined
}

function parseWireGuardAddresses(value: unknown): string[] | undefined {
    const rawList = Array.isArray(value)
        ? value.map(v => String(v))
        : typeof value === 'string'
            ? value.split(',')
            : []
    const out: string[] = []
    for (const entry of rawList) {
        const trimmed = entry.trim()
        if (!trimmed) continue
        if (trimmed.includes('/')) {
            out.push(trimmed)
        } else if (trimmed.includes(':')) {
            out.push(`${trimmed}/128`)
        } else {
            out.push(`${trimmed}/32`)
        }
    }
    return out.length ? out : undefined
}

function splitHostPort(endpoint: string, defaultPort: number): { host: string; port: number } | null {
    const trimmed = endpoint.trim()
    if (!trimmed) return null
    if (trimmed.startsWith('[')) {
        const closeIdx = trimmed.indexOf(']')
        if (closeIdx < 0) return null
        const host = trimmed.slice(1, closeIdx)
        const rest = trimmed.slice(closeIdx + 1)
        if (!rest) return { host, port: defaultPort }
        if (!rest.startsWith(':')) return null
        const port = parseInt(rest.slice(1), 10)
        return Number.isFinite(port) && port > 0 && port <= 65535 ? { host, port } : null
    }
    const lastColon = trimmed.lastIndexOf(':')
    if (lastColon === -1) return { host: trimmed, port: defaultPort }
    const host = trimmed.slice(0, lastColon)
    const port = parseInt(trimmed.slice(lastColon + 1), 10)
    if (!host || !Number.isFinite(port) || port <= 0 || port > 65535) return null
    return { host, port }
}

/**
 * Parse any supported share link
 */
export function parseShareLink(link: string): ParsedLink | null {
    link = link.trim()
    const lower = link.toLowerCase()

    if (lower.startsWith('vless://')) {
        return parseVlessLink(link)
    } else if (lower.startsWith('vmess://')) {
        return parseVmessLink(link)
    } else if (lower.startsWith('trojan://')) {
        return parseTrojanLink(link)
    } else if (lower.startsWith('ss://')) {
        return parseShadowsocksLink(link)
    } else if (lower.startsWith('hysteria2://') || lower.startsWith('hy2://')) {
        return parseHysteria2Link(link)
    } else if (lower.startsWith('tuic://')) {
        return parseTuicLink(link)
    } else if (lower.startsWith('anytls://')) {
        return parseAnyTlsLink(link)
    } else if (lower.startsWith('wireguard://') || lower.startsWith('wg://')) {
        return parseWireGuardLink(link)
    } else if (lower.startsWith('ikev2://')) {
        return parseIkev2Link(link)
    } else if (lower.startsWith('openvpn://')) {
        return parseOpenVpnLink(link)
    }

    return null
}

/**
 * Detect whether a text payload is a raw OpenVPN `.ovpn` configuration
 */
export function looksLikeOvpn(text: string): boolean {
    const hasRemote = /^\s*remote\s+\S+/im.test(text)
    const hasMarker = /^\s*(client|dev\s+(tun|tap)|proto\s+(udp|tcp)|<ca>|<tls-crypt|<tls-auth>|tls-client)\b/im.test(text)
    return hasRemote && hasMarker
}

/**
 * Parse a raw OpenVPN `.ovpn` file (inline certs/keys preserved; remote host/port/proto extracted)
 */
export function parseOvpnConfig(raw: string, fallbackName?: string): ParsedLink | null {
    const content = raw.replace(/^\uFEFF/, '').trim()
    if (!looksLikeOvpn(content)) return null

    let remoteHost = ''
    let remotePort = 1194
    let proto: 'udp' | 'tcp' = 'udp'
    let requiresAuth = false
    let inBlock = false

    for (const rawLine of content.split(/\r?\n/)) {
        const line = rawLine.trim()
        if (!line) continue
        if (inBlock) {
            if (/^<\/[^>]+>$/.test(line)) inBlock = false
            continue
        }
        if (line.startsWith('#') || line.startsWith(';')) continue
        if (/^<[^/][^>]*>$/.test(line)) {
            inBlock = true
            continue
        }
        const parts = line.split(/\s+/)
        const dir = parts[0].toLowerCase()
        if (dir === 'remote' && parts.length >= 2 && !remoteHost) {
            remoteHost = parts[1].replace(/^"|"$/g, '')
            if (parts[2] && /^\d+$/.test(parts[2])) remotePort = parseInt(parts[2], 10)
            if (parts[3]) proto = parts[3].toLowerCase().startsWith('tcp') ? 'tcp' : 'udp'
        } else if ((dir === 'port' || dir === 'rport') && parts[1] && /^\d+$/.test(parts[1])) {
            remotePort = parseInt(parts[1], 10)
        } else if (dir === 'proto' && parts[1]) {
            proto = parts[1].toLowerCase().startsWith('tcp') ? 'tcp' : 'udp'
        } else if (dir === 'auth-user-pass') {
            requiresAuth = true
        }
    }

    if (!remoteHost) return null
    const name = (fallbackName || '').trim() || `OpenVPN-${remoteHost}`
    return {
        protocol: 'openvpn',
        name,
        config: {
            uuid: '',
            address: remoteHost,
            port: remotePort,
            transport: 'tcp',
            security: 'none'
        },
        openvpnConfig: {
            ovpnContent: content,
            remoteHost,
            remotePort,
            proto,
            requiresAuth
        }
    }
}

/**
 * Parse openvpn://[user:pass@]host[:port]/?ovpn=<base64>#name
 */
export function parseOpenVpnLink(link: string): ParsedLink | null {
    try {
        const uri = new URL(link.replace(/^openvpn:\/\//i, 'http://'))
        const ovpnB64 = uri.searchParams.get('ovpn') || uri.searchParams.get('config')
        if (!ovpnB64) return null
        const ovpnContent = decodeBase64Text(ovpnB64)
        const name = safeDecodeURIComponent(uri.hash.slice(1)) || undefined
        const parsed = parseOvpnConfig(ovpnContent, name)
        if (!parsed) return null
        parsed.username = safeDecodeURIComponent(uri.username) || undefined
        parsed.password = safeDecodeURIComponent(uri.password) || undefined
        const passphrase = uri.searchParams.get('passphrase')
        if (passphrase && parsed.openvpnConfig) {
            parsed.openvpnConfig.keyPassphrase = safeDecodeURIComponent(passphrase)
        }
        return parsed
    } catch {
        return null
    }
}

/**
 * Parse IKEv2 share link
 * Format: ikev2://username:password@host[:500]?auth=eap&remoteId=vpn.example.com#name
 * Or PSK: ikev2://psk@host[:500]?auth=psk&remoteId=vpn.example.com#name
 */
export function parseIkev2Link(link: string): ParsedLink | null {
    try {
        const uri = new URL(link.replace(/^ikev2:\/\//i, 'http://'))
        const address = uri.hostname.replace(/^\[|\]$/g, '')
        if (!address) return null
        const port = parseInt(uri.port || '500', 10)
        const name = safeDecodeURIComponent(uri.hash.slice(1)) || `IKEv2-${address}`
        const params = uri.searchParams
        const rawAuth = (params.get('auth') || params.get('authType') || 'eap').trim().toLowerCase()
        const ikev2AuthType: 'eap' | 'psk' = rawAuth === 'psk' ? 'psk' : 'eap'
        const rawUser = safeDecodeURIComponent(uri.username)
        const rawPass = safeDecodeURIComponent(uri.password)
        const username = ikev2AuthType === 'psk' ? '' : rawUser
        const password = ikev2AuthType === 'psk' ? (rawPass || rawUser) : rawPass
        const ikev2RemoteId = params.get('remoteId') || params.get('remote_id') || params.get('identity') || undefined

        const config: SingboxProfile = {
            uuid: '',
            address,
            port,
            transport: 'tcp',
            security: 'none'
        }

        return {
            protocol: 'ikev2',
            name,
            config,
            username,
            password,
            ikev2AuthType,
            ikev2RemoteId
        }
    } catch (error) {
        console.error('Failed to parse IKEv2 link:', error)
        return null
    }
}

/**
 * Parse VLESS link
 * Format: vless://uuid@host:port?type=ws&security=tls&...#name
 */
export function parseVlessLink(link: string): ParsedLink | null {
    try {
        const urlStr = link.replace(/^vless:\/\//i, 'http://')
        const url = new URL(urlStr)

        const uuid = safeDecodeURIComponent(url.username)
        const address = url.hostname.replace(/^\[|\]$/g, '')
        const port = parseInt(url.port || '443', 10)
        const name = safeDecodeURIComponent(url.hash.slice(1)) || `VLESS-${address}`

        const params = url.searchParams
        const rawType = params.get('type') || 'tcp'
        const transport = (rawType === 'splithttp' ? 'xhttp' : rawType) as SingboxTransport
        const security = (params.get('security') || 'none') as SingboxSecurity
        const extra = params.has('extra') ? JSON.parse(params.get('extra')!) : undefined
        if (extra !== undefined && (!extra || Array.isArray(extra) || typeof extra !== 'object')) {
            throw new Error('XHTTP extra must be a JSON object')
        }
        const mode = params.get('mode') || params.get('xhttpMode') ||
            (typeof extra?.mode === 'string' ? extra.mode : undefined)

        const config: SingboxProfile = {
            uuid,
            address,
            port,
            encryption: params.get('encryption') || 'none',
            transport,
            security,
            ech: params.get('ech') || undefined,
            sni: params.get('sni') || undefined,
            fingerprint: params.get('fp') || 'chrome',
            alpn: parseAlpnList(params.get('alpn')),
            allowInsecure: parseBoolParam(params.get('allowInsecure') || params.get('insecure')) || undefined,
            path: params.get('path') || undefined,
            host: params.get('host') || params.get('sni') || undefined,
            serviceName: params.get('serviceName') || undefined,
            mode,
            extra,
            // Reality
            publicKey: params.get('pbk') || undefined,
            shortId: params.get('sid') || undefined,
            spiderX: params.get('spx') || undefined,
            flow: params.get('flow') || undefined
        }

        return { protocol: 'vless', name, config }
    } catch (error) {
        console.error('Failed to parse VLESS link:', error)
        return null
    }
}

/**
 * Parse VMess link
 * Format: vmess://base64(json)
 */
export function parseVmessLink(link: string): ParsedLink | null {
    try {
        const base64 = link.replace(/^vmess:\/\//i, '')
        const json = JSON.parse(decodeBase64Text(base64))

        const name = json.ps || `VMess-${json.add}`

        let transport: SingboxTransport = 'tcp'
        if (json.net === 'ws') transport = 'ws'
        else if (json.net === 'grpc') transport = 'grpc'
        else if (json.net === 'httpupgrade' || json.net === 'http') transport = 'httpupgrade'
        else if (json.net === 'xhttp' || json.net === 'splithttp') transport = 'xhttp'

        const config: SingboxProfile = {
            uuid: json.id,
            address: json.add,
            port: parseInt(json.port, 10),
            encryption: json.scy || 'auto',
            transport,
            security: json.tls === 'tls' ? 'tls' : 'none',
            sni: json.sni || json.add,
            fingerprint: json.fp || 'chrome',
            alpn: parseAlpnList(json.alpn),
            path: json.path || undefined,
            host: json.host || json.sni || undefined,
            serviceName: transport === 'grpc' ? (json.path || undefined) : undefined
        }

        return { protocol: 'vmess', name, config }
    } catch (error) {
        console.error('Failed to parse VMess link:', error)
        return null
    }
}

/**
 * Parse Trojan link
 * Format: trojan://password@host:port?security=tls&...#name
 */
export function parseTrojanLink(link: string): ParsedLink | null {
    try {
        const urlStr = link.replace(/^trojan:\/\//i, 'http://')
        const url = new URL(urlStr)

        const password = safeDecodeURIComponent(url.username)
        const address = url.hostname.replace(/^\[|\]$/g, '')
        const port = parseInt(url.port || '443', 10)
        const name = safeDecodeURIComponent(url.hash.slice(1)) || `Trojan-${address}`

        const params = url.searchParams
        const rawType = params.get('type') || 'tcp'
        const transport = (rawType === 'splithttp' ? 'xhttp' : rawType) as SingboxTransport
        const security = (params.get('security') || 'tls') as SingboxSecurity

        const config: SingboxProfile = {
            uuid: password,
            address,
            port,
            transport,
            security,
            ech: params.get('ech') || undefined,
            sni: params.get('sni') || undefined,
            fingerprint: params.get('fp') || 'chrome',
            alpn: parseAlpnList(params.get('alpn')),
            allowInsecure: parseBoolParam(params.get('allowInsecure') || params.get('insecure')) || undefined,
            path: params.get('path') || undefined,
            host: params.get('host') || params.get('sni') || undefined,
            serviceName: params.get('serviceName') || undefined,
            publicKey: params.get('pbk') || undefined,
            shortId: params.get('sid') || undefined,
            spiderX: params.get('spx') || undefined
        }

        return { protocol: 'trojan', name, config }
    } catch (error) {
        console.error('Failed to parse Trojan link:', error)
        return null
    }
}

/**
 * Parse Shadowsocks link
 * Format: ss://base64(method:password)@host:port#name (SIP002)
 * Or: ss://method:password@host:port#name
 * Or: ss://base64(method:password@host:port)#name (legacy)
 */
export function parseShadowsocksLink(link: string): ParsedLink | null {
    try {
        let name = ''
        let remaining = link.replace(/^ss:\/\//i, '')

        const hashIndex = remaining.indexOf('#')
        if (hashIndex !== -1) {
            name = safeDecodeURIComponent(remaining.slice(hashIndex + 1))
            remaining = remaining.slice(0, hashIndex)
        }

        // Strip query params (e.g. ?plugin=...) if present
        const queryIndex = remaining.indexOf('?')
        if (queryIndex !== -1) {
            remaining = remaining.slice(0, queryIndex)
        }

        let method: string
        let password: string
        let address: string
        let port: number

        if (remaining.includes('@')) {
            const atIndex = remaining.lastIndexOf('@')
            const userInfoPart = remaining.slice(0, atIndex)
            const serverPart = remaining.slice(atIndex + 1).replace(/\/+$/, '')

            const decodedUser = safeDecodeURIComponent(userInfoPart)
            const credText = decodedUser.includes(':') ? decodedUser : decodeBase64Text(userInfoPart)
            const colonIdx = credText.indexOf(':')
            if (colonIdx <= 0) return null
            method = credText.slice(0, colonIdx)
            password = credText.slice(colonIdx + 1)

            const parsedEndpoint = splitHostPort(serverPart, 8388)
            if (!parsedEndpoint) return null
            address = parsedEndpoint.host
            port = parsedEndpoint.port
        } else {
            const decoded = decodeBase64Text(remaining)
            const atIdx = decoded.lastIndexOf('@')
            if (atIdx < 0) throw new Error('Invalid SS format')
            const creds = decoded.slice(0, atIdx)
            const serverPart = decoded.slice(atIdx + 1)
            const colonIdx = creds.indexOf(':')
            if (colonIdx <= 0) throw new Error('Invalid SS credentials')
            method = creds.slice(0, colonIdx)
            password = creds.slice(colonIdx + 1)
            const parsedEndpoint = splitHostPort(serverPart, 8388)
            if (!parsedEndpoint) throw new Error('Invalid SS server')
            address = parsedEndpoint.host
            port = parsedEndpoint.port
        }

        name = name || `SS-${address}`

        const config: SingboxProfile = {
            uuid: password,
            address,
            port,
            method,
            transport: 'tcp',
            security: 'none'
        }

        return { protocol: 'shadowsocks', name, config }
    } catch (error) {
        console.error('Failed to parse Shadowsocks link:', error)
        return null
    }
}

/**
 * Parse Hysteria2 link (supports both hysteria2:// and hy2://, plus mport & pinSHA256)
 */
export function parseHysteria2Link(link: string): ParsedLink | null {
    try {
        const uri = new URL(link.replace(/^(hysteria2|hy2):\/\//i, 'http://'))
        const password = uri.password
            ? `${safeDecodeURIComponent(uri.username)}:${safeDecodeURIComponent(uri.password)}`
            : safeDecodeURIComponent(uri.username)
        const address = uri.hostname.replace(/^\[|\]$/g, '')
        const port = parseInt(uri.port || '443', 10)
        const name = safeDecodeURIComponent(uri.hash.substring(1)) || `Hysteria2-${address}`

        const params = uri.searchParams
        const sni = params.get('sni') || address
        const obfs = params.get('obfs') || undefined
        const obfsPassword = params.get('obfs-password') || undefined
        const fp = params.get('fp') || 'chrome'
        const alpn = parseAlpnList(params.get('alpn'))
        const mport = params.get('mport') || undefined
        const pinSha256 = params.get('pinSHA256') || params.get('pinsha256') || undefined

        const config: SingboxProfile = {
            uuid: password,
            address,
            port,
            transport: 'tcp',
            security: 'tls',
            sni,
            ech: params.get('ech') || undefined,
            fingerprint: fp,
            alpn,
            allowInsecure: parseBoolParam(params.get('insecure') || params.get('allowInsecure') || params.get('allow_insecure')),
            hysteriaObfs: obfs,
            hysteriaObfsPassword: obfsPassword,
            hysteriaObfsMinPacketSize: Number(params.get('minPacketSize')) || 512,
            hysteriaObfsMaxPacketSize: Number(params.get('maxPacketSize')) || 1200,
            ...(mport ? { hysteriaMport: mport } : {}),
            ...(pinSha256 ? { hysteriaPinSha256: pinSha256 } : {})
        }

        return { protocol: 'hysteria2', name, config }
    } catch (e) {
        console.error('Failed to parse Hysteria2 link:', e)
        return null
    }
}

/**
 * Parse TUIC v5 link
 * Format: tuic://uuid:password@host:port?congestion_control=bbr&udp_relay_mode=native&alpn=h3&sni=...#name
 */
export function parseTuicLink(link: string): ParsedLink | null {
    try {
        const uri = new URL(link.replace(/^tuic:\/\//i, 'http://'))
        const uuid = safeDecodeURIComponent(uri.username)
        const tuicPassword = safeDecodeURIComponent(uri.password)
        const address = uri.hostname.replace(/^\[|\]$/g, '')
        const port = parseInt(uri.port || '443', 10)
        if (!uuid || !address) return null
        const name = safeDecodeURIComponent(uri.hash.substring(1)) || `TUIC-${address}`

        const params = uri.searchParams
        const sni = params.get('sni') || address
        const congestionControl = params.get('congestion_control') || 'bbr'
        const udpRelayMode = params.get('udp_relay_mode') || 'native'
        const alpn = parseAlpnList(params.get('alpn')) || ['h3']
        const zeroRttHandshake = parseBoolParam(params.get('zero_rtt_handshake') || params.get('reduce_rtt'))
        const heartbeat = params.get('heartbeat') || undefined
        const allowInsecure = parseBoolParam(params.get('allow_insecure') || params.get('insecure') || params.get('allowInsecure'))

        const config: SingboxProfile = {
            uuid,
            tuicPassword,
            address,
            port,
            transport: 'tcp',
            security: 'tls',
            sni,
            alpn,
            allowInsecure,
            congestionControl,
            udpRelayMode,
            zeroRttHandshake,
            ...(heartbeat ? { heartbeat } : {})
        }

        return { protocol: 'tuic', name, config }
    } catch (e) {
        console.error('Failed to parse TUIC link:', e)
        return null
    }
}

/**
 * Parse AnyTLS link
 * Format: anytls://password@host:port?sni=...&insecure=1&fp=chrome&alpn=...#name
 */
export function parseAnyTlsLink(link: string): ParsedLink | null {
    try {
        const uri = new URL(link.replace(/^anytls:\/\//i, 'http://'))
        const password = uri.password
            ? `${safeDecodeURIComponent(uri.username)}:${safeDecodeURIComponent(uri.password)}`
            : safeDecodeURIComponent(uri.username)
        const address = uri.hostname.replace(/^\[|\]$/g, '')
        const port = parseInt(uri.port || '443', 10)
        if (!password || !address) return null
        const name = safeDecodeURIComponent(uri.hash.substring(1)) || `AnyTLS-${address}`

        const params = uri.searchParams
        const sni = params.get('sni') || address
        const alpn = parseAlpnList(params.get('alpn'))
        const allowInsecure = parseBoolParam(params.get('insecure') || params.get('allowInsecure') || params.get('allow_insecure'))
        const idleSessionCheckInterval = params.get('idle_session_check_interval') || undefined
        const idleSessionTimeout = params.get('idle_session_timeout') || undefined
        const minIdleRaw = params.get('min_idle_session')
        const minIdleSession = minIdleRaw !== null && !Number.isNaN(parseInt(minIdleRaw, 10))
            ? parseInt(minIdleRaw, 10)
            : undefined

        const config: SingboxProfile = {
            uuid: password,
            address,
            port,
            transport: 'tcp',
            security: 'tls',
            sni,
            fingerprint: params.get('fp') || 'chrome',
            alpn,
            allowInsecure,
            ...(idleSessionCheckInterval ? { idleSessionCheckInterval } : {}),
            ...(idleSessionTimeout ? { idleSessionTimeout } : {}),
            ...(minIdleSession !== undefined ? { minIdleSession } : {})
        }

        return { protocol: 'anytls', name, config }
    } catch (e) {
        console.error('Failed to parse AnyTLS link:', e)
        return null
    }
}

/**
 * Parse WireGuard share link (wireguard:// or wg://)
 * Format: wireguard://privateKey@host:port?publickey=...&address=172.16.0.2/32&mtu=1280&reserved=1,2,3#name
 */
export function parseWireGuardLink(link: string): ParsedLink | null {
    try {
        const uri = new URL(link.replace(/^(wireguard|wg):\/\//i, 'http://'))
        const wgPrivateKey = safeDecodeURIComponent(uri.username)
        const address = uri.hostname.replace(/^\[|\]$/g, '')
        const port = parseInt(uri.port || '51820', 10)
        const params = uri.searchParams
        const wgPublicKey = params.get('publickey') || params.get('publicKey') || params.get('pbk') || ''
        if (!wgPrivateKey || !wgPublicKey || !address) return null

        const name = safeDecodeURIComponent(uri.hash.substring(1)) || `WireGuard-${address}`
        const wgPresharedKey = params.get('presharedkey') || params.get('presharedKey') || params.get('psk') || undefined
        const wgAddress = parseWireGuardAddresses(params.get('address') || params.get('ip')) || ['10.0.0.2/32']
        const mtuNum = parseInt(params.get('mtu') || '', 10)
        const wgMtu = Number.isFinite(mtuNum) && mtuNum >= 1280 && mtuNum <= 1500 ? mtuNum : 1408
        const wgReserved = parseWireGuardReserved(params.get('reserved'))
        const keepaliveNum = parseInt(params.get('keepalive') || params.get('persistent_keepalive') || '', 10)
        const wgKeepalive = Number.isFinite(keepaliveNum) && keepaliveNum > 0 ? keepaliveNum : undefined

        const config: SingboxProfile = {
            uuid: '',
            address,
            port,
            transport: 'tcp',
            security: 'none',
            wgPrivateKey,
            wgPublicKey,
            ...(wgPresharedKey ? { wgPresharedKey } : {}),
            wgAddress,
            wgMtu,
            ...(wgReserved ? { wgReserved } : {}),
            ...(wgKeepalive ? { wgKeepalive } : {})
        }

        return { protocol: 'wireguard', name, config }
    } catch (e) {
        console.error('Failed to parse WireGuard link:', e)
        return null
    }
}

/**
 * Parse standard WireGuard .conf INI file ([Interface] + [Peer])
 */
export function parseWireGuardConf(raw: string, defaultName?: string): ParsedLink | null {
    if (!/^\s*\[Interface\]/im.test(raw) || !/^\s*\[Peer\]/im.test(raw)) {
        return null
    }
    let section = ''
    let privateKey = ''
    let publicKey = ''
    let presharedKey: string | undefined
    let addressRaw = ''
    let endpoint = ''
    let mtu: number | undefined
    let keepalive: number | undefined
    let reserved: number[] | undefined

    for (const rawLine of raw.split(/\r?\n/)) {
        const trimmed = rawLine.trim()
        if (!trimmed) continue
        // Allow WARP-style `# reserved = 1,2,3` comment metadata
        if (trimmed.startsWith('#') || trimmed.startsWith(';')) {
            const commentMatch = trimmed.match(/^[#;]\s*reserved\s*=\s*(.+)$/i)
            if (commentMatch && !reserved) {
                reserved = parseWireGuardReserved(commentMatch[1])
            }
            continue
        }
        const secMatch = trimmed.match(/^\[([^\]]+)\]$/)
        if (secMatch) {
            section = secMatch[1].trim().toLowerCase()
            continue
        }
        const eqIdx = trimmed.indexOf('=')
        if (eqIdx <= 0) continue
        const key = trimmed.slice(0, eqIdx).trim().toLowerCase()
        const value = trimmed.slice(eqIdx + 1).trim()
        if (section === 'interface') {
            if (key === 'privatekey') privateKey = value
            else if (key === 'address') addressRaw = addressRaw ? `${addressRaw},${value}` : value
            else if (key === 'mtu') {
                const n = parseInt(value, 10)
                if (Number.isFinite(n) && n >= 1280 && n <= 1500) mtu = n
            } else if (key === 'reserved') {
                reserved = parseWireGuardReserved(value)
            }
        } else if (section === 'peer') {
            if (key === 'publickey') publicKey = value
            else if (key === 'presharedkey') presharedKey = value
            else if (key === 'endpoint') endpoint = value
            else if (key === 'persistentkeepalive') {
                const n = parseInt(value, 10)
                if (Number.isFinite(n) && n > 0) keepalive = n
            } else if (key === 'reserved') {
                reserved = parseWireGuardReserved(value)
            }
        }
    }

    const parsedEndpoint = splitHostPort(endpoint, 51820)
    if (!privateKey || !publicKey || !parsedEndpoint) return null
    const wgAddress = parseWireGuardAddresses(addressRaw) || ['10.0.0.2/32']
    const name = defaultName?.trim() || `WireGuard-${parsedEndpoint.host}`

    return {
        protocol: 'wireguard',
        name,
        config: {
            uuid: '',
            address: parsedEndpoint.host,
            port: parsedEndpoint.port,
            transport: 'tcp',
            security: 'none',
            wgPrivateKey: privateKey,
            wgPublicKey: publicKey,
            ...(presharedKey ? { wgPresharedKey: presharedKey } : {}),
            wgAddress,
            wgMtu: mtu || 1408,
            ...(reserved ? { wgReserved: reserved } : {}),
            ...(keepalive ? { wgKeepalive: keepalive } : {})
        }
    }
}

/**
 * Parse sing-box JSON configuration (outbounds + 1.14 WireGuard endpoints)
 */
export function parseSingboxJson(raw: string): ParsedLink[] {
    let doc: any
    try {
        doc = JSON.parse(raw)
    } catch {
        return []
    }
    if (!doc || typeof doc !== 'object') return []
    const results: ParsedLink[] = []

    const convertWireGuard = (item: any): ParsedLink | null => {
        const peer = Array.isArray(item.peers) && item.peers.length > 0 ? item.peers[0] : item
        const host = String(peer.address || peer.server || item.server || '').trim()
        const port = Number(peer.port || peer.server_port || item.server_port || 51820)
        const wgPrivateKey = String(item.private_key || '').trim()
        const wgPublicKey = String(peer.public_key || item.peer_public_key || '').trim()
        if (!host || !wgPrivateKey || !wgPublicKey) return null
        const wgPresharedKey = String(peer.pre_shared_key || item.pre_shared_key || '').trim() || undefined
        const wgAddress = parseWireGuardAddresses(item.address || item.local_address) || ['10.0.0.2/32']
        const wgMtu = typeof item.mtu === 'number' && item.mtu >= 1280 && item.mtu <= 1500 ? item.mtu : 1408
        const wgReserved = parseWireGuardReserved(peer.reserved ?? item.reserved)
        const keepalive = Number(peer.persistent_keepalive_interval || 0)
        const name = String(item.tag || `WireGuard-${host}`)
        return {
            protocol: 'wireguard',
            name,
            config: {
                uuid: '',
                address: host,
                port,
                transport: 'tcp',
                security: 'none',
                wgPrivateKey,
                wgPublicKey,
                ...(wgPresharedKey ? { wgPresharedKey } : {}),
                wgAddress,
                wgMtu,
                ...(wgReserved ? { wgReserved } : {}),
                ...(keepalive > 0 ? { wgKeepalive: keepalive } : {})
            }
        }
    }

    const endpoints: any[] = Array.isArray(doc.endpoints) ? doc.endpoints : []
    for (const ep of endpoints) {
        if (ep?.type === 'wireguard') {
            const parsed = convertWireGuard(ep)
            if (parsed) results.push(parsed)
        }
    }

    const outbounds: any[] = Array.isArray(doc.outbounds)
        ? doc.outbounds
        : Array.isArray(doc)
            ? doc
            : []

    for (const ob of outbounds) {
        if (!ob || typeof ob !== 'object') continue
        const type = String(ob.type || '').toLowerCase()
        if (type === 'wireguard') {
            const parsed = convertWireGuard(ob)
            if (parsed) results.push(parsed)
            continue
        }
        const address = String(ob.server || '').trim()
        const port = Number(ob.server_port || 443)
        if (!address || !Number.isFinite(port)) continue
        const name = String(ob.tag || `${type}-${address}`)
        const tls = ob.tls && typeof ob.tls === 'object' ? ob.tls : null
        const reality = tls?.reality?.enabled ? tls.reality : null
        const security: SingboxSecurity = reality ? 'reality' : tls?.enabled ? 'tls' : 'none'
        const sni = tls?.server_name || undefined
        const fingerprint = tls?.utls?.fingerprint || 'chrome'
        const alpn = parseAlpnList(tls?.alpn)
        const allowInsecure = Boolean(tls?.insecure) || undefined
        const tr = ob.transport && typeof ob.transport === 'object' ? ob.transport : null
        const rawTrType = String(tr?.type || 'tcp').toLowerCase()
        const transport: SingboxTransport = (['ws', 'grpc', 'httpupgrade', 'xhttp'].includes(rawTrType) ? rawTrType : 'tcp') as SingboxTransport
        const path = tr?.path || undefined
        const host = tr?.headers?.Host || tr?.headers?.host || tr?.host || undefined
        const serviceName = tr?.service_name || undefined

        if (type === 'vless') {
            if (!ob.uuid) continue
            results.push({
                protocol: 'vless',
                name,
                config: {
                    uuid: String(ob.uuid),
                    address,
                    port,
                    encryption: ob.encryption || 'none',
                    transport,
                    security,
                    sni,
                    fingerprint,
                    alpn,
                    allowInsecure,
                    path,
                    host: Array.isArray(host) ? host[0] : host,
                    serviceName,
                    mode: tr?.mode || undefined,
                    flow: ob.flow || undefined,
                    publicKey: reality?.public_key || undefined,
                    shortId: reality?.short_id || undefined
                }
            })
        } else if (type === 'vmess') {
            if (!ob.uuid) continue
            results.push({
                protocol: 'vmess',
                name,
                config: {
                    uuid: String(ob.uuid),
                    address,
                    port,
                    encryption: ob.security || 'auto',
                    transport,
                    security,
                    sni,
                    fingerprint,
                    alpn,
                    allowInsecure,
                    path,
                    host: Array.isArray(host) ? host[0] : host,
                    serviceName
                }
            })
        } else if (type === 'trojan') {
            if (!ob.password) continue
            results.push({
                protocol: 'trojan',
                name,
                config: {
                    uuid: String(ob.password),
                    address,
                    port,
                    transport,
                    security: security === 'none' ? 'tls' : security,
                    sni,
                    fingerprint,
                    alpn,
                    allowInsecure,
                    path,
                    host: Array.isArray(host) ? host[0] : host,
                    serviceName,
                    publicKey: reality?.public_key || undefined,
                    shortId: reality?.short_id || undefined
                }
            })
        } else if (type === 'shadowsocks') {
            if (!ob.method || !ob.password) continue
            results.push({
                protocol: 'shadowsocks',
                name,
                config: {
                    uuid: String(ob.password),
                    address,
                    port,
                    method: String(ob.method),
                    transport: 'tcp',
                    security: 'none'
                }
            })
        } else if (type === 'hysteria2') {
            const mport = Array.isArray(ob.server_ports)
                ? ob.server_ports.map((r: string) => String(r).replace(':', '-')).join(',')
                : undefined
            const pinSha256 = Array.isArray(tls?.certificate_public_key_sha256) && tls.certificate_public_key_sha256[0]
                ? String(tls.certificate_public_key_sha256[0])
                : undefined
            results.push({
                protocol: 'hysteria2',
                name,
                config: {
                    uuid: String(ob.password || ''),
                    address,
                    port: Number(ob.server_port || 443),
                    transport: 'tcp',
                    security: 'tls',
                    sni: sni || address,
                    alpn,
                    allowInsecure,
                    hysteriaObfs: ob.obfs?.type || undefined,
                    hysteriaObfsPassword: ob.obfs?.password || undefined,
                    hysteriaObfsMinPacketSize: ob.obfs?.min_packet_size || 512,
                    hysteriaObfsMaxPacketSize: ob.obfs?.max_packet_size || 1200,
                    ...(mport ? { hysteriaMport: mport } : {}),
                    ...(pinSha256 ? { hysteriaPinSha256: pinSha256 } : {})
                }
            })
        } else if (type === 'tuic') {
            if (!ob.uuid) continue
            results.push({
                protocol: 'tuic',
                name,
                config: {
                    uuid: String(ob.uuid),
                    tuicPassword: String(ob.password || ''),
                    address,
                    port,
                    transport: 'tcp',
                    security: 'tls',
                    sni: sni || address,
                    alpn: alpn || ['h3'],
                    allowInsecure,
                    congestionControl: ob.congestion_control || 'bbr',
                    udpRelayMode: ob.udp_relay_mode || 'native',
                    zeroRttHandshake: Boolean(ob.zero_rtt_handshake),
                    ...(ob.heartbeat ? { heartbeat: String(ob.heartbeat) } : {})
                }
            })
        } else if (type === 'anytls') {
            if (!ob.password) continue
            results.push({
                protocol: 'anytls',
                name,
                config: {
                    uuid: String(ob.password),
                    address,
                    port,
                    transport: 'tcp',
                    security: 'tls',
                    sni: sni || address,
                    fingerprint,
                    alpn,
                    allowInsecure,
                    ...(ob.idle_session_check_interval ? { idleSessionCheckInterval: String(ob.idle_session_check_interval) } : {}),
                    ...(ob.idle_session_timeout ? { idleSessionTimeout: String(ob.idle_session_timeout) } : {}),
                    ...(typeof ob.min_idle_session === 'number' ? { minIdleSession: ob.min_idle_session } : {})
                }
            })
        }
    }

    return results
}

// --- Zero-dependency Clash / Clash.Meta / Mihomo YAML `proxies:` parser ---

function stripYamlComment(line: string): string {
    let quote: '"' | "'" | null = null
    for (let i = 0; i < line.length; i++) {
        const ch = line[i]
        if (quote) {
            if (ch === '\\' && quote === '"') { i++; continue }
            if (ch === quote) quote = null
        } else if (ch === '"' || ch === "'") {
            quote = ch
        } else if (ch === '#' && (i === 0 || /\s/.test(line[i - 1]))) {
            return line.slice(0, i).trimEnd()
        }
    }
    return line.trimEnd()
}

function splitTopLevel(input: string, delimiter: string): string[] {
    const parts: string[] = []
    let depthBrace = 0
    let depthBracket = 0
    let quote: '"' | "'" | null = null
    let start = 0
    for (let i = 0; i < input.length; i++) {
        const ch = input[i]
        if (quote) {
            if (ch === '\\' && quote === '"') { i++; continue }
            if (ch === quote) quote = null
        } else if (ch === '"' || ch === "'") {
            quote = ch
        } else if (ch === '{') depthBrace++
        else if (ch === '}') depthBrace--
        else if (ch === '[') depthBracket++
        else if (ch === ']') depthBracket--
        else if (ch === delimiter && depthBrace === 0 && depthBracket === 0) {
            parts.push(input.slice(start, i).trim())
            start = i + 1
        }
    }
    const tail = input.slice(start).trim()
    if (tail) parts.push(tail)
    return parts
}

function parseYamlValue(rawVal: string): any {
    const val = rawVal.trim()
    if (!val || val === '~' || val === 'null') return null
    if (val === 'true') return true
    if (val === 'false') return false
    if ((val.startsWith('"') && val.endsWith('"')) || (val.startsWith("'") && val.endsWith("'"))) {
        const inner = val.slice(1, -1)
        return val.startsWith('"') ? inner.replace(/\\"/g, '"').replace(/\\\\/g, '\\') : inner.replace(/''/g, "'")
    }
    if (val.startsWith('{') && val.endsWith('}')) {
        const obj: Record<string, any> = {}
        for (const pair of splitTopLevel(val.slice(1, -1), ',')) {
            const colonIdx = findKeyValueColon(pair)
            if (colonIdx > 0) {
                const k = parseYamlScalarKey(pair.slice(0, colonIdx))
                obj[k] = parseYamlValue(pair.slice(colonIdx + 1))
            }
        }
        return obj
    }
    if (val.startsWith('[') && val.endsWith(']')) {
        const inner = val.slice(1, -1).trim()
        if (!inner) return []
        return splitTopLevel(inner, ',').map(parseYamlValue)
    }
    if (/^-?\d+$/.test(val)) return parseInt(val, 10)
    if (/^-?\d+\.\d+$/.test(val)) return parseFloat(val)
    return val
}

function parseYamlScalarKey(rawKey: string): string {
    const k = rawKey.trim()
    if ((k.startsWith('"') && k.endsWith('"')) || (k.startsWith("'") && k.endsWith("'"))) {
        return k.slice(1, -1)
    }
    return k
}

function findKeyValueColon(line: string): number {
    let quote: '"' | "'" | null = null
    for (let i = 0; i < line.length; i++) {
        const ch = line[i]
        if (quote) {
            if (ch === '\\' && quote === '"') { i++; continue }
            if (ch === quote) quote = null
        } else if (ch === '"' || ch === "'") {
            quote = ch
        } else if (ch === ':' && (i + 1 === line.length || /\s/.test(line[i + 1]))) {
            return i
        }
    }
    return -1
}

function parseClashProxyEntries(raw: string): Record<string, any>[] {
    const lines = raw.split(/\r?\n/)
    let inProxies = false
    let proxiesIndent = -1
    const entries: Record<string, any>[] = []
    let current: Record<string, any> | null = null
    let itemIndent = -1
    const stack: Array<{ indent: number; target: any; key?: string }> = []

    const flushCurrent = () => {
        if (current) {
            entries.push(current)
            current = null
            stack.length = 0
        }
    }

    for (const rawLine of lines) {
        const cleaned = stripYamlComment(rawLine)
        if (!cleaned.trim()) continue
        const indent = cleaned.length - cleaned.trimStart().length
        const trimmed = cleaned.trim()

        if (!inProxies) {
            if (/^proxies\s*:\s*$/.test(trimmed)) {
                inProxies = true
                proxiesIndent = indent
            }
            continue
        }

        if (indent <= proxiesIndent && !trimmed.startsWith('-')) {
            // Reached next top-level section (e.g. proxy-groups:, rules:)
            break
        }

        // New proxy list item
        if (trimmed.startsWith('- ') || trimmed === '-') {
            if (current && itemIndent >= 0 && indent > itemIndent) {
                // Nested sequence item (e.g. alpn:\n  - h2)
                while (stack.length > 0 && stack[stack.length - 1].indent >= indent) {
                    stack.pop()
                }
                const parent = stack[stack.length - 1]
                const valStr = trimmed.slice(1).trim()
                if (parent && parent.key) {
                    if (!Array.isArray(parent.target[parent.key])) {
                        parent.target[parent.key] = []
                    }
                    parent.target[parent.key].push(parseYamlValue(valStr))
                }
                continue
            }

            flushCurrent()
            itemIndent = indent
            const afterDash = trimmed.slice(1).trim()
            if (afterDash.startsWith('{') && afterDash.endsWith('}')) {
                const obj = parseYamlValue(afterDash)
                if (obj && typeof obj === 'object') entries.push(obj)
                continue
            }
            current = {}
            stack.push({ indent, target: current })
            if (afterDash) {
                const colonIdx = findKeyValueColon(afterDash)
                if (colonIdx > 0) {
                    const key = parseYamlScalarKey(afterDash.slice(0, colonIdx))
                    const rest = afterDash.slice(colonIdx + 1).trim()
                    if (rest) {
                        current[key] = parseYamlValue(rest)
                    } else {
                        current[key] = {}
                        stack.push({ indent: indent + 2, target: current, key })
                    }
                }
            }
            continue
        }

        if (!current) continue

        while (stack.length > 1 && stack[stack.length - 1].indent >= indent) {
            stack.pop()
        }

        let targetObj = current
        const top = stack[stack.length - 1]
        if (top && top.key) {
            if (!top.target[top.key] || typeof top.target[top.key] !== 'object' || Array.isArray(top.target[top.key])) {
                top.target[top.key] = {}
            }
            targetObj = top.target[top.key]
        }

        const colonIdx = findKeyValueColon(trimmed)
        if (colonIdx > 0) {
            const key = parseYamlScalarKey(trimmed.slice(0, colonIdx))
            const rest = trimmed.slice(colonIdx + 1).trim()
            if (rest) {
                targetObj[key] = parseYamlValue(rest)
            } else {
                targetObj[key] = {}
                stack.push({ indent, target: targetObj, key })
            }
        }
    }

    flushCurrent()
    return entries
}

/**
 * Parse Clash / Clash.Meta / Mihomo YAML subscription
 */
export function parseClashYaml(raw: string): ParsedLink[] {
    if (!/^\s*proxies\s*:\s*$/m.test(raw)) return []
    const proxies = parseClashProxyEntries(raw)
    const results: ParsedLink[] = []

    for (const p of proxies) {
        const type = String(p.type || '').toLowerCase()
        const address = String(p.server || '').trim()
        const port = Number(p.port || 443)
        const name = String(p.name || `${type}-${address}`)
        if (!address || !Number.isFinite(port)) continue

        const allowInsecure = Boolean(p['skip-cert-verify']) || undefined
        const alpn = parseAlpnList(p.alpn)
        const fingerprint = String(p['client-fingerprint'] || 'chrome')
        const rawNet = String(p.network || 'tcp').toLowerCase()
        const transport: SingboxTransport = (rawNet === 'splithttp' ? 'xhttp' : ['ws', 'grpc', 'httpupgrade', 'xhttp'].includes(rawNet) ? rawNet : 'tcp') as SingboxTransport
        const wsOpts = p['ws-opts'] || {}
        const grpcOpts = p['grpc-opts'] || {}
        const realityOpts = p['reality-opts'] || null
        const xhttpOpts = p['xhttp-opts'] || {}
        const path = wsOpts.path || xhttpOpts.path || undefined
        const host = wsOpts.headers?.Host || wsOpts.headers?.host || xhttpOpts.host || undefined
        const serviceName = grpcOpts['grpc-service-name'] || undefined

        if (type === 'vless') {
            if (!p.uuid) continue
            const security: SingboxSecurity = realityOpts?.['public-key'] ? 'reality' : p.tls ? 'tls' : 'none'
            results.push({
                protocol: 'vless',
                name,
                config: {
                    uuid: String(p.uuid),
                    address,
                    port,
                    encryption: p.encryption || 'none',
                    transport,
                    security,
                    sni: p.servername || p.sni || undefined,
                    fingerprint,
                    alpn,
                    allowInsecure,
                    path,
                    host,
                    serviceName,
                    mode: xhttpOpts.mode || undefined,
                    flow: p.flow || undefined,
                    publicKey: realityOpts?.['public-key'] || undefined,
                    shortId: realityOpts?.['short-id'] || undefined
                }
            })
        } else if (type === 'vmess') {
            if (!p.uuid) continue
            results.push({
                protocol: 'vmess',
                name,
                config: {
                    uuid: String(p.uuid),
                    address,
                    port,
                    encryption: p.cipher || 'auto',
                    transport,
                    security: p.tls ? 'tls' : 'none',
                    sni: p.servername || p.sni || undefined,
                    fingerprint,
                    alpn,
                    allowInsecure,
                    path,
                    host,
                    serviceName
                }
            })
        } else if (type === 'trojan') {
            if (!p.password) continue
            const security: SingboxSecurity = realityOpts?.['public-key'] ? 'reality' : 'tls'
            results.push({
                protocol: 'trojan',
                name,
                config: {
                    uuid: String(p.password),
                    address,
                    port,
                    transport,
                    security,
                    sni: p.sni || p.servername || undefined,
                    fingerprint,
                    alpn,
                    allowInsecure,
                    path,
                    host,
                    serviceName,
                    publicKey: realityOpts?.['public-key'] || undefined,
                    shortId: realityOpts?.['short-id'] || undefined
                }
            })
        } else if (type === 'ss') {
            if (!p.cipher || !p.password) continue
            results.push({
                protocol: 'shadowsocks',
                name,
                config: {
                    uuid: String(p.password),
                    address,
                    port,
                    method: String(p.cipher),
                    transport: 'tcp',
                    security: 'none'
                }
            })
        } else if (type === 'hysteria2') {
            if (!p.password) continue
            const mport = p.ports ? String(p.ports) : undefined
            const pinSha256 = p.fingerprint ? String(p.fingerprint) : undefined
            results.push({
                protocol: 'hysteria2',
                name,
                config: {
                    uuid: String(p.password),
                    address,
                    port,
                    transport: 'tcp',
                    security: 'tls',
                    sni: p.sni || address,
                    alpn,
                    allowInsecure,
                    hysteriaObfs: p.obfs || undefined,
                    hysteriaObfsPassword: p['obfs-password'] || undefined,
                    ...(mport ? { hysteriaMport: mport } : {}),
                    ...(pinSha256 ? { hysteriaPinSha256: pinSha256 } : {})
                }
            })
        } else if (type === 'tuic') {
            if (!p.uuid) continue
            results.push({
                protocol: 'tuic',
                name,
                config: {
                    uuid: String(p.uuid),
                    tuicPassword: String(p.password || ''),
                    address,
                    port,
                    transport: 'tcp',
                    security: 'tls',
                    sni: p.sni || address,
                    alpn: alpn || ['h3'],
                    allowInsecure,
                    congestionControl: p['congestion-controller'] || 'bbr',
                    udpRelayMode: p['udp-relay-mode'] || 'native',
                    zeroRttHandshake: Boolean(p['reduce-rtt']),
                    ...(p['heartbeat-interval'] ? { heartbeat: `${p['heartbeat-interval']}ms` } : {})
                }
            })
        } else if (type === 'anytls') {
            if (!p.password) continue
            results.push({
                protocol: 'anytls',
                name,
                config: {
                    uuid: String(p.password),
                    address,
                    port,
                    transport: 'tcp',
                    security: 'tls',
                    sni: p.sni || address,
                    fingerprint,
                    alpn,
                    allowInsecure,
                    ...(p['idle-session-check-interval'] ? { idleSessionCheckInterval: `${p['idle-session-check-interval']}s` } : {}),
                    ...(p['idle-session-timeout'] ? { idleSessionTimeout: `${p['idle-session-timeout']}s` } : {}),
                    ...(typeof p['min-idle-session'] === 'number' ? { minIdleSession: p['min-idle-session'] } : {})
                }
            })
        } else if (type === 'wireguard') {
            const wgPrivateKey = String(p['private-key'] || '').trim()
            const wgPublicKey = String(p['public-key'] || '').trim()
            if (!wgPrivateKey || !wgPublicKey) continue
            const addrs: string[] = []
            if (p.ip) addrs.push(String(p.ip))
            if (p.ipv6) addrs.push(String(p.ipv6))
            const wgAddress = parseWireGuardAddresses(addrs) || ['10.0.0.2/32']
            const wgPresharedKey = p['pre-shared-key'] ? String(p['pre-shared-key']) : undefined
            const wgReserved = parseWireGuardReserved(p.reserved)
            const wgMtu = typeof p.mtu === 'number' && p.mtu >= 1280 && p.mtu <= 1500 ? p.mtu : 1408
            results.push({
                protocol: 'wireguard',
                name,
                config: {
                    uuid: '',
                    address,
                    port,
                    transport: 'tcp',
                    security: 'none',
                    wgPrivateKey,
                    wgPublicKey,
                    ...(wgPresharedKey ? { wgPresharedKey } : {}),
                    wgAddress,
                    wgMtu,
                    ...(wgReserved ? { wgReserved } : {})
                }
            })
        }
    }

    return results
}

function parseDecodedImportPayload(text: string, fallbackName?: string): ParsedLink[] {
    const trimmed = text.trim()
    if (!trimmed) return []

    // 0. OpenVPN .ovpn file
    if (looksLikeOvpn(trimmed)) {
        const ovpn = parseOvpnConfig(trimmed, fallbackName)
        return ovpn ? [ovpn] : []
    }

    // 1. WireGuard .conf INI
    if (/^\s*\[Interface\]/im.test(trimmed) && /^\s*\[Peer\]/im.test(trimmed)) {
        const wg = parseWireGuardConf(trimmed, fallbackName)
        return wg ? [wg] : []
    }

    // 2. sing-box JSON (outbounds / endpoints)
    if (trimmed.startsWith('{') || trimmed.startsWith('[')) {
        const sbLinks = parseSingboxJson(trimmed)
        if (sbLinks.length > 0) return sbLinks
    }

    // 3. Clash / Clash.Meta / Mihomo YAML
    if (/^\s*proxies\s*:\s*$/m.test(trimmed)) {
        const clashLinks = parseClashYaml(trimmed)
        if (clashLinks.length > 0) return clashLinks
    }

    // 4. Plain URI lines
    const lines = trimmed.split(/\r?\n/).map(l => l.trim()).filter(Boolean)
    const links: ParsedLink[] = []
    for (const line of lines) {
        if (SUPPORTED_URI_RE.test(line)) {
            const parsed = parseShareLink(line)
            if (parsed) links.push(parsed)
        }
    }
    return links
}

/**
 * Parse any clipboard/file/subscription payload:
 * - Single or multi-line share URIs (vless, vmess, trojan, ss, hy2/hysteria2, tuic, anytls, wireguard/wg)
 * - WireGuard .conf INI
 * - sing-box JSON (outbounds + endpoints)
 * - Clash / Mihomo YAML (proxies:)
 * - Base64-encoded version of any of the above
 */
export function parseImportPayload(raw: string, fallbackName?: string): ParsedLink[] {
    const trimmed = raw.trim()
    if (!trimmed) return []

    const direct = parseDecodedImportPayload(trimmed, fallbackName)
    if (direct.length > 0) return direct

    // Try Base64 decoding when not directly recognized
    try {
        const decoded = decodeBase64Text(trimmed)
        if (decoded && decoded !== trimmed) {
            return parseDecodedImportPayload(decoded, fallbackName)
        }
    } catch {
        // Not valid base64
    }
    return []
}

/**
 * Generate share link from profile (for export)
 */
export function generateShareLink(protocol: VpnProtocol, name: string, config: SingboxProfile): string {
    const host = config.address.includes(':') && !config.address.startsWith('[') ? `[${config.address}]` : config.address
    switch (protocol) {
        case 'vless': {
            const params = new URLSearchParams()
            params.set('type', config.transport)
            params.set('security', config.security)
            if (config.ech) params.set('ech', config.ech)
            if (config.sni) params.set('sni', config.sni)
            if (config.fingerprint) params.set('fp', config.fingerprint)
            if (config.alpn) params.set('alpn', config.alpn.join(','))
            if (config.allowInsecure) params.set('allowInsecure', '1')
            if (config.path) params.set('path', config.path)
            if (config.host) params.set('host', config.host)
            if (config.serviceName) params.set('serviceName', config.serviceName)
            if (config.encryption) params.set('encryption', config.encryption)
            if (config.mode) params.set('mode', config.mode)
            if (config.extra) params.set('extra', JSON.stringify(config.extra))
            if (config.publicKey) params.set('pbk', config.publicKey)
            if (config.shortId) params.set('sid', config.shortId)
            if (config.spiderX) params.set('spx', config.spiderX)
            if (config.flow) params.set('flow', config.flow)

            return `vless://${config.uuid}@${host}:${config.port}?${params.toString()}#${encodeURIComponent(name)}`
        }

        case 'vmess': {
            const json = {
                v: '2',
                ps: name,
                add: config.address,
                port: config.port,
                id: config.uuid,
                scy: config.encryption || 'auto',
                net: config.transport,
                tls: config.security === 'tls' ? 'tls' : '',
                path: config.path || '',
                host: config.host || '',
                fp: config.fingerprint || 'chrome',
                alpn: config.alpn?.join(',') || '',
                sni: config.sni || ''
            }
            return `vmess://${encodeBase64Text(JSON.stringify(json))}`
        }

        case 'trojan': {
            const params = new URLSearchParams()
            params.set('type', config.transport)
            params.set('security', config.security)
            if (config.ech) params.set('ech', config.ech)
            if (config.sni) params.set('sni', config.sni)
            if (config.fingerprint) params.set('fp', config.fingerprint)
            if (config.alpn) params.set('alpn', config.alpn.join(','))
            if (config.allowInsecure) params.set('allowInsecure', '1')
            if (config.path) params.set('path', config.path)
            if (config.host) params.set('host', config.host)
            if (config.serviceName) params.set('serviceName', config.serviceName)

            return `trojan://${encodeURIComponent(config.uuid)}@${host}:${config.port}?${params.toString()}#${encodeURIComponent(name)}`
        }

        case 'hysteria2': {
            const params = new URLSearchParams()
            if (config.sni) params.set('sni', config.sni)
            if (config.ech) params.set('ech', config.ech)
            if (config.alpn?.length) params.set('alpn', config.alpn.join(','))
            if (config.allowInsecure) params.set('insecure', '1')
            if (config.hysteriaMport) params.set('mport', config.hysteriaMport)
            if (config.hysteriaPinSha256) params.set('pinSHA256', config.hysteriaPinSha256)
            if (config.hysteriaObfs) params.set('obfs', config.hysteriaObfs)
            if (config.hysteriaObfsPassword) params.set('obfs-password', config.hysteriaObfsPassword)
            if (config.hysteriaObfs === 'gecko') {
                params.set('minPacketSize', String(config.hysteriaObfsMinPacketSize || 512))
                params.set('maxPacketSize', String(config.hysteriaObfsMaxPacketSize || 1200))
            }
            return `hysteria2://${encodeURIComponent(config.uuid)}@${host}:${config.port}?${params.toString()}#${encodeURIComponent(name)}`
        }

        case 'tuic': {
            const params = new URLSearchParams()
            params.set('congestion_control', config.congestionControl || 'bbr')
            params.set('udp_relay_mode', config.udpRelayMode || 'native')
            if (config.alpn?.length) params.set('alpn', config.alpn.join(','))
            if (config.sni) params.set('sni', config.sni)
            if (config.allowInsecure) params.set('allow_insecure', '1')
            if (config.zeroRttHandshake) params.set('zero_rtt_handshake', '1')
            if (config.heartbeat) params.set('heartbeat', config.heartbeat)
            const auth = config.tuicPassword
                ? `${encodeURIComponent(config.uuid)}:${encodeURIComponent(config.tuicPassword)}`
                : encodeURIComponent(config.uuid)
            return `tuic://${auth}@${host}:${config.port}?${params.toString()}#${encodeURIComponent(name)}`
        }

        case 'anytls': {
            const params = new URLSearchParams()
            if (config.sni) params.set('sni', config.sni)
            if (config.fingerprint) params.set('fp', config.fingerprint)
            if (config.alpn?.length) params.set('alpn', config.alpn.join(','))
            if (config.allowInsecure) params.set('insecure', '1')
            if (config.idleSessionCheckInterval) params.set('idle_session_check_interval', config.idleSessionCheckInterval)
            if (config.idleSessionTimeout) params.set('idle_session_timeout', config.idleSessionTimeout)
            if (config.minIdleSession !== undefined) params.set('min_idle_session', String(config.minIdleSession))
            return `anytls://${encodeURIComponent(config.uuid)}@${host}:${config.port}?${params.toString()}#${encodeURIComponent(name)}`
        }

        case 'wireguard': {
            if (!config.wgPrivateKey || !config.wgPublicKey) return ''
            const params = new URLSearchParams()
            params.set('publickey', config.wgPublicKey)
            if (config.wgPresharedKey) params.set('presharedkey', config.wgPresharedKey)
            if (config.wgAddress?.length) params.set('address', config.wgAddress.join(','))
            if (config.wgMtu) params.set('mtu', String(config.wgMtu))
            if (config.wgReserved?.length === 3) params.set('reserved', config.wgReserved.join(','))
            if (config.wgKeepalive) params.set('keepalive', String(config.wgKeepalive))
            return `wireguard://${encodeURIComponent(config.wgPrivateKey)}@${host}:${config.port}?${params.toString()}#${encodeURIComponent(name)}`
        }

        case 'shadowsocks': {
            const encoded = encodeBase64Text(`${config.method}:${config.uuid}`)
            return `ss://${encoded}@${host}:${config.port}#${encodeURIComponent(name)}`
        }

        default:
            return ''
    }
}

/**
 * Parse Subscription data from headers and body
 * Supports Plain/Base64 URIs, sing-box JSON, Clash/Mihomo YAML, and WireGuard .conf
 */
export function parseSubscriptionData(content: string, headers: Record<string, string>, url: string) {
    let links: ParsedLink[] = []
    try {
        links = parseImportPayload(content)
    } catch (e) {
        console.error('Failed to parse subscription content:', e)
    }

    let upload = 0
    let download = 0
    let total = 0
    let expire = 0
    let name = 'Subscription'

    const titleHeader = headers['profile-title']
    if (titleHeader) {
        if (titleHeader.startsWith('base64:')) {
            try { name = decodeBase64Text(titleHeader.replace('base64:', '')) } catch { name = titleHeader }
        } else {
            name = titleHeader
        }
    } else {
        try { name = new URL(url).hostname } catch {}
    }

    const userInfo = headers['subscription-userinfo']
    if (userInfo) {
        const parts = userInfo.split(';')
        for (const part of parts) {
            const [key, value] = part.trim().split('=')
            if (!key || !value) continue

            const num = parseInt(value, 10)
            if (isNaN(num)) continue

            if (key.toLowerCase() === 'upload') upload = num
            else if (key.toLowerCase() === 'download') download = num
            else if (key.toLowerCase() === 'total') total = num
            else if (key.toLowerCase() === 'expire') expire = num
        }
    }

    return {
        name,
        links,
        upload,
        download,
        total,
        expire
    }
}
