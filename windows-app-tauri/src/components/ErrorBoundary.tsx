import React from 'react'

interface State {
    hasError: boolean
    message: string
}

export default class ErrorBoundary extends React.Component<{ children: React.ReactNode }, State> {
    constructor(props: { children: React.ReactNode }) {
        super(props)
        this.state = { hasError: false, message: '' }
    }

    static getDerivedStateFromError(error: Error): State {
        return {
            hasError: true,
            message: error?.message || 'An unexpected UI error occurred.'
        }
    }

    componentDidCatch(error: Error, info: React.ErrorInfo) {
        console.error('Secure VPN UI ErrorBoundary caught:', error, info)
    }

    render() {
        if (!this.state.hasError) {
            return this.props.children
        }
        return (
            <div
                style={{
                    width: '100vw',
                    height: '100vh',
                    display: 'flex',
                    flexDirection: 'column',
                    alignItems: 'center',
                    justifyContent: 'center',
                    gap: '14px',
                    padding: '32px',
                    background: '#0b0f1a',
                    color: '#f8fafc',
                    fontFamily: 'Segoe UI, system-ui, sans-serif',
                    textAlign: 'center'
                }}
            >
                <h2 style={{ margin: 0, fontSize: '1.25rem' }}>Secure VPN Interface Interrupted</h2>
                <p style={{ margin: 0, maxWidth: '420px', fontSize: '0.88rem', color: '#94a3b8' }}>
                    {this.state.message}
                </p>
                <button
                    type="button"
                    onClick={() => window.location.reload()}
                    style={{
                        padding: '10px 20px',
                        borderRadius: '10px',
                        border: '1px solid rgba(96, 165, 250, 0.5)',
                        background: '#2563eb',
                        color: '#ffffff',
                        fontWeight: 600,
                        cursor: 'pointer'
                    }}
                >
                    Reload Interface
                </button>
            </div>
        )
    }
}
