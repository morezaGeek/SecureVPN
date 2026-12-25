import { useEffect, useId, useMemo, useRef, useState } from 'react'
import { Copy, Check, X } from 'lucide-react'
import { encodeQrMatrix, encodeQrSvgPath } from '../utils/qrCode'

interface QrModalProps {
    title: string
    value: string
    onClose: () => void
}

/**
 * Accessible native <dialog> QR Share Modal (zero network requests; SVG rendered locally).
 */
export default function QrModal({ title, value, onClose }: QrModalProps) {
    const dialogRef = useRef<HTMLDialogElement>(null)
    const titleId = useId()
    const [copied, setCopied] = useState(false)

    const qr = useMemo(() => {
        try {
            const matrix = encodeQrMatrix(value)
            return { ...encodeQrSvgPath(matrix, 4), error: null as string | null }
        } catch (err) {
            return { viewBox: 0, path: '', error: String(err) }
        }
    }, [value])

    useEffect(() => {
        const el = dialogRef.current
        if (!el) return
        if (typeof el.showModal === 'function' && !el.open) {
            el.showModal()
        }
        const handleClose = () => onClose()
        el.addEventListener('close', handleClose)
        return () => el.removeEventListener('close', handleClose)
    }, [onClose])

    const handleCopy = async () => {
        try {
            await navigator.clipboard.writeText(value)
            setCopied(true)
            setTimeout(() => setCopied(false), 2000)
        } catch {
            // Clipboard unavailable
        }
    }

    const handleBackdropPointerDown = (e: React.PointerEvent<HTMLDialogElement>) => {
        const el = dialogRef.current
        if (!el) return
        const rect = el.getBoundingClientRect()
        const outside = e.clientX < rect.left || e.clientX > rect.right || e.clientY < rect.top || e.clientY > rect.bottom
        if (outside) el.close()
    }

    return (
        <dialog
            ref={dialogRef}
            aria-labelledby={titleId}
            {...({ closedby: 'any' } as Record<string, unknown>)}
            onPointerDown={handleBackdropPointerDown}
            className="native-qr-dialog"
            style={{
                padding: 0,
                border: '1px solid var(--border-color)',
                borderRadius: '16px',
                background: 'var(--bg-secondary)',
                color: 'var(--text-primary)',
                maxWidth: '380px',
                width: '92vw',
                boxShadow: '0 24px 64px rgba(0, 0, 0, 0.55)',
                overscrollBehavior: 'contain'
            }}
        >
            <div style={{ padding: '18px 20px', display: 'flex', flexDirection: 'column', gap: '14px' }}>
                <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: '12px' }}>
                    <h1 id={titleId} style={{ fontSize: '1rem', fontWeight: 700, margin: 0, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                        {title}
                    </h1>
                    <button
                        type="button"
                        className="modal-close"
                        aria-label="Close QR code dialog"
                        onClick={() => dialogRef.current?.close()}
                    >
                        <X size={18} aria-hidden="true" />
                    </button>
                </div>

                {qr.error ? (
                    <p style={{ color: 'var(--accent-red)', fontSize: 13 }}>{qr.error}</p>
                ) : (
                    <div
                        style={{
                            background: '#ffffff',
                            padding: '14px',
                            borderRadius: '12px',
                            display: 'flex',
                            justifyContent: 'center',
                            alignItems: 'center',
                            alignSelf: 'center'
                        }}
                    >
                        <svg
                            viewBox={`0 0 ${qr.viewBox} ${qr.viewBox}`}
                            width={240}
                            height={240}
                            role="img"
                            aria-label={`QR code for ${title}`}
                            shapeRendering="crispEdges"
                        >
                            <rect width={qr.viewBox} height={qr.viewBox} fill="#ffffff" />
                            <path d={qr.path} fill="#000000" />
                        </svg>
                    </div>
                )}

                <p style={{ fontSize: 12, color: 'var(--text-secondary)', textAlign: 'center', margin: 0 }}>
                    Generated locally offline. Scan with SecureVPN Android to import this profile.
                </p>

                <div style={{ display: 'flex', gap: '8px', justifyContent: 'flex-end' }}>
                    <button type="button" className="btn btn-secondary" onClick={handleCopy}>
                        {copied ? <Check size={15} aria-hidden="true" /> : <Copy size={15} aria-hidden="true" />}
                        {copied ? 'Copied' : 'Copy Link'}
                    </button>
                    <button type="button" className="btn btn-primary" autoFocus onClick={() => dialogRef.current?.close()}>
                        Done
                    </button>
                </div>
            </div>
        </dialog>
    )
}
