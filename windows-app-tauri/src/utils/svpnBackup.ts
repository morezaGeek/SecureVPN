// Cross-platform encrypted `.svpn` backup codec (format: svpn-v1)
// Cryptography: PBKDF2-HMAC-SHA256 (600,000 iterations) + AES-256-GCM (12-byte IV, 16-byte salt).
// Fully interoperable with SecureVPN Android's SvpnBackupCodec.kt.

import type { VpnProfile, VpnSubscription } from '../types'
import { createDefaultProfile } from '../types'
import { generateShareLink, parseImportPayload } from './linkParser'

export const SVPN_FORMAT = 'svpn-v1'
export const SVPN_PBKDF2_ITERATIONS = 600_000

export interface SvpnEnvelope {
    format: typeof SVPN_FORMAT
    kdf: 'PBKDF2-SHA256'
    iterations: number
    cipher: 'AES-256-GCM'
    salt: string
    iv: string
    ciphertext: string
}

export interface SvpnBackupPayload {
    version: 1
    exportedAt: number
    platform: 'windows' | 'android' | 'linux'
    shareLinks: string[]
    subscriptions: Array<{ name: string; url: string }>
    profiles?: VpnProfile[]
}

function bytesToBase64(bytes: Uint8Array): string {
    let bin = ''
    for (let i = 0; i < bytes.length; i++) {
        bin += String.fromCharCode(bytes[i])
    }
    return btoa(bin)
}

function base64ToBytes(b64: string): Uint8Array {
    const clean = b64.trim()
    const raw = atob(clean)
    const out = new Uint8Array(raw.length)
    for (let i = 0; i < raw.length; i++) {
        out[i] = raw.charCodeAt(i)
    }
    return out
}

async function deriveAesKey(password: string, salt: Uint8Array, iterations: number): Promise<CryptoKey> {
    const subtle = globalThis.crypto.subtle
    const keyMaterial = await subtle.importKey(
        'raw',
        new TextEncoder().encode(password),
        'PBKDF2',
        false,
        ['deriveKey']
    )
    return subtle.deriveKey(
        {
            name: 'PBKDF2',
            salt: salt as unknown as BufferSource,
            iterations,
            hash: 'SHA-256'
        },
        keyMaterial,
        { name: 'AES-GCM', length: 256 },
        false,
        ['encrypt', 'decrypt']
    )
}

export function buildPortableShareLinks(profiles: VpnProfile[]): string[] {
    const links: string[] = []
    for (const p of profiles) {
        if (p.protocol === 'ikev2' && p.serverAddress) {
            const params = new URLSearchParams()
            const auth = p.ikev2AuthType === 'psk' ? 'psk' : 'eap'
            params.set('auth', auth)
            if (p.ikev2RemoteId) params.set('remoteId', p.ikev2RemoteId)
            const host = p.serverAddress.includes(':') && !p.serverAddress.startsWith('[')
                ? `[${p.serverAddress}]` : p.serverAddress
            const cred = auth === 'psk'
                ? encodeURIComponent(p.password || '')
                : `${encodeURIComponent(p.username || '')}:${encodeURIComponent(p.password || '')}`
            links.push(`ikev2://${cred}@${host}:${p.port || 500}?${params.toString()}#${encodeURIComponent(p.name)}`)
            continue
        }
        if (p.protocol === 'openvpn' && p.openvpnConfig?.ovpnContent && p.serverAddress) {
            const host = p.serverAddress.includes(':') && !p.serverAddress.startsWith('[')
                ? `[${p.serverAddress}]` : p.serverAddress
            const cred = p.username || p.password
                ? `${encodeURIComponent(p.username || '')}:${encodeURIComponent(p.password || '')}@`
                : ''
            const b64 = bytesToBase64(new TextEncoder().encode(p.openvpnConfig.ovpnContent))
                .replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '')
            const params = new URLSearchParams()
            params.set('ovpn', b64)
            if (p.openvpnConfig.keyPassphrase) params.set('passphrase', p.openvpnConfig.keyPassphrase)
            links.push(`openvpn://${cred}${host}:${p.port || 1194}/?${params.toString()}#${encodeURIComponent(p.name)}`)
            continue
        }
        if (p.protocol === 'openconnect' && p.serverAddress) {
            const params = new URLSearchParams()
            if (p.skipCertificateVerification) params.set('insecure', '1')
            if (p.disableDtls) params.set('dtls', '0')
            if (p.mtu) params.set('mtu', String(p.mtu))
            const host = p.serverAddress.includes(':') && !p.serverAddress.startsWith('[')
                ? `[${p.serverAddress}]` : p.serverAddress
            const cred = `${encodeURIComponent(p.username || '')}:${encodeURIComponent(p.password || '')}`
            links.push(`openconnect://${cred}@${host}:${p.port || 443}?${params.toString()}#${encodeURIComponent(p.name)}`)
            continue
        }
        if (p.singboxConfig) {
            try {
                const uri = generateShareLink(p.protocol, p.name, {
                    ...p.singboxConfig,
                    address: p.serverAddress,
                    port: p.port
                })
                if (uri) links.push(uri)
            } catch {
                // Skip un-exportable profile in shareLinks (still retained in profiles[])
            }
        }
    }
    return links
}

export async function encryptSvpnBackup(
    profiles: VpnProfile[],
    subscriptions: VpnSubscription[],
    password: string,
    iterations: number = SVPN_PBKDF2_ITERATIONS
): Promise<string> {
    if (!password || password.length < 4) {
        throw new Error('Backup password must be at least 4 characters')
    }
    const payload: SvpnBackupPayload = {
        version: 1,
        exportedAt: Date.now(),
        platform: 'windows',
        shareLinks: buildPortableShareLinks(profiles),
        subscriptions: subscriptions.map(s => ({ name: s.name, url: s.url })),
        profiles
    }
    const salt = globalThis.crypto.getRandomValues(new Uint8Array(16))
    const iv = globalThis.crypto.getRandomValues(new Uint8Array(12))
    const key = await deriveAesKey(password, salt, iterations)
    const plaintext = new TextEncoder().encode(JSON.stringify(payload))
    const cipherBuf = await globalThis.crypto.subtle.encrypt(
        { name: 'AES-GCM', iv: iv as unknown as BufferSource },
        key,
        plaintext
    )
    const envelope: SvpnEnvelope = {
        format: SVPN_FORMAT,
        kdf: 'PBKDF2-SHA256',
        iterations,
        cipher: 'AES-256-GCM',
        salt: bytesToBase64(salt),
        iv: bytesToBase64(iv),
        ciphertext: bytesToBase64(new Uint8Array(cipherBuf))
    }
    return JSON.stringify(envelope, null, 2)
}

export async function decryptSvpnBackup(
    rawEnvelope: string,
    password: string
): Promise<{ profiles: VpnProfile[]; subscriptions: Array<{ name: string; url: string }> }> {
    let env: SvpnEnvelope
    try {
        env = JSON.parse(rawEnvelope)
    } catch {
        throw new Error('Invalid .svpn backup file')
    }
    if (env?.format !== SVPN_FORMAT || env.kdf !== 'PBKDF2-SHA256' || env.cipher !== 'AES-256-GCM') {
        throw new Error('Unsupported backup format (expected svpn-v1)')
    }
    const iterations = Number(env.iterations)
    if (!Number.isInteger(iterations) || iterations < 10_000 || iterations > 2_000_000) {
        throw new Error('Invalid KDF iteration count in backup')
    }
    const salt = base64ToBytes(env.salt)
    const iv = base64ToBytes(env.iv)
    const ciphertext = base64ToBytes(env.ciphertext)
    const key = await deriveAesKey(password, salt, iterations)
    let plainBuf: ArrayBuffer
    try {
        plainBuf = await globalThis.crypto.subtle.decrypt(
            { name: 'AES-GCM', iv: iv as unknown as BufferSource },
            key,
            ciphertext as unknown as BufferSource
        )
    } catch {
        throw new Error('Incorrect password or corrupted .svpn backup file')
    }

    const payload = JSON.parse(new TextDecoder().decode(plainBuf)) as SvpnBackupPayload
    const restoredProfiles: VpnProfile[] = []
    if (payload.platform === 'windows' && Array.isArray(payload.profiles) && payload.profiles.length > 0) {
        for (const p of payload.profiles) {
            restoredProfiles.push({
                ...createDefaultProfile(),
                ...p,
                id: crypto.randomUUID(),
                createdAt: Date.now()
            })
        }
    } else if (Array.isArray(payload.shareLinks)) {
        for (const link of payload.shareLinks) {
            const parsed = parseImportPayload(link)
            for (const item of parsed) {
                restoredProfiles.push({
                    ...createDefaultProfile(),
                    name: item.name,
                    serverAddress: item.config.address,
                    protocol: item.protocol,
                    port: item.config.port,
                    username: item.username || '',
                    password: item.password || '',
                    ikev2AuthType: item.ikev2AuthType,
                    ikev2RemoteId: item.ikev2RemoteId,
                    singboxConfig: item.protocol === 'ikev2' ? undefined : item.config
                })
            }
        }
    }

    const restoredSubs = Array.isArray(payload.subscriptions)
        ? payload.subscriptions.filter(s => s && typeof s.url === 'string' && s.url.trim().length > 0)
        : []

    return { profiles: restoredProfiles, subscriptions: restoredSubs }
}
