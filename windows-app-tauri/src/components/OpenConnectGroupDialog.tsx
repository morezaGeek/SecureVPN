import { useEffect, useId, useMemo, useRef, useState } from 'react'
import { Server, Search, X } from 'lucide-react'
import { useVpn } from '../context/VpnContext'
import type { OpenConnectAuthGroup } from '../types'

export default function OpenConnectGroupDialog() {
    const { openConnectGroupPrompt, confirmOpenConnectGroup, cancelOpenConnectGroup } = useVpn()
    const dialogRef = useRef<HTMLDialogElement>(null)
    const searchInputRef = useRef<HTMLInputElement>(null)
    const confirmActionRef = useRef(false)
    const titleId = useId()
    const descId = useId()

    const [selectedValue, setSelectedValue] = useState('')
    const [query, setQuery] = useState('')

    useEffect(() => {
        if (!openConnectGroupPrompt) {
            setQuery('')
            return
        }
        setSelectedValue(openConnectGroupPrompt.initialGroupValue || openConnectGroupPrompt.groups[0]?.value || '')
        setQuery('')
    }, [openConnectGroupPrompt])

    useEffect(() => {
        const dialog = dialogRef.current
        if (!dialog) return

        if (openConnectGroupPrompt) {
            confirmActionRef.current = false
            if (!dialog.open) {
                dialog.showModal()
            }
            if (openConnectGroupPrompt.groups.length > 6) {
                requestAnimationFrame(() => searchInputRef.current?.focus())
            }
        } else if (dialog.open) {
            dialog.close()
        }
    }, [openConnectGroupPrompt])

    // Fallback for browsers without native closedby="any" light-dismiss support.
    useEffect(() => {
        const dialog = dialogRef.current
        if (!dialog || ('closedBy' in HTMLDialogElement.prototype)) return

        const isOutside = (e: PointerEvent) => {
            const rect = dialog.getBoundingClientRect()
            return e.clientX < rect.left || e.clientX > rect.right || e.clientY < rect.top || e.clientY > rect.bottom
        }

        let pressedOutside = false
        const onPointerDown = (e: PointerEvent) => {
            pressedOutside = isOutside(e)
        }
        const onPointerUp = (e: PointerEvent) => {
            if (pressedOutside && isOutside(e) && dialog.open) {
                dialog.close('cancel')
            }
            pressedOutside = false
        }

        dialog.addEventListener('pointerdown', onPointerDown)
        dialog.addEventListener('pointerup', onPointerUp)
        return () => {
            dialog.removeEventListener('pointerdown', onPointerDown)
            dialog.removeEventListener('pointerup', onPointerUp)
        }
    }, [])

    const filteredGroups = useMemo(() => {
        if (!openConnectGroupPrompt) return []
        const q = query.trim().toLocaleLowerCase()
        if (!q) return openConnectGroupPrompt.groups
        return openConnectGroupPrompt.groups.filter(
            g => g.label.toLocaleLowerCase().includes(q) || g.value.toLocaleLowerCase().includes(q)
        )
    }, [openConnectGroupPrompt, query])

    const activeGroup: OpenConnectAuthGroup | undefined = useMemo(() => {
        if (!openConnectGroupPrompt) return undefined
        return openConnectGroupPrompt.groups.find(g => g.value === selectedValue) ?? filteredGroups[0]
    }, [openConnectGroupPrompt, selectedValue, filteredGroups])

    const handleClose = () => {
        const dialog = dialogRef.current
        const value = dialog?.returnValue ?? ''
        if (dialog) dialog.returnValue = ''

        if (confirmActionRef.current || value === 'confirm') {
            confirmActionRef.current = false
            return
        }
        if (openConnectGroupPrompt) {
            cancelOpenConnectGroup()
        }
    }

    const submitGroup = (group: OpenConnectAuthGroup | undefined) => {
        if (!group) return
        confirmActionRef.current = true
        dialogRef.current?.close('confirm')
        void confirmOpenConnectGroup(group)
    }

    return (
        <dialog
            ref={dialogRef}
            className="oc-group-dialog"
            aria-labelledby={titleId}
            aria-describedby={descId}
            onClose={handleClose}
            {...({ closedby: 'any' } as Record<string, unknown>)}
        >
            {openConnectGroupPrompt && (
                <form
                    method="dialog"
                    className="oc-group-form"
                    onSubmit={e => {
                        e.preventDefault()
                        submitGroup(activeGroup)
                    }}
                >
                    <div className="modal-header">
                        <div className="oc-group-header-text">
                            <h1 id={titleId} className="modal-title oc-group-title">
                                <Server size={16} aria-hidden="true" />
                                <span>Select Server Group</span>
                            </h1>
                            <p id={descId} className="oc-group-subtitle">
                                {openConnectGroupPrompt.profile.name} • {openConnectGroupPrompt.profile.serverAddress}
                            </p>
                        </div>
                        <button
                            type="button"
                            className="modal-close"
                            aria-label="Close"
                            onClick={() => dialogRef.current?.close('cancel')}
                        >
                            <X size={18} aria-hidden="true" />
                        </button>
                    </div>

                    <div className="oc-group-body">
                        {openConnectGroupPrompt.groups.length > 6 && (
                            <div className="oc-group-search">
                                <Search size={14} aria-hidden="true" className="oc-group-search-icon" />
                                <input
                                    ref={searchInputRef}
                                    type="search"
                                    className="form-input oc-group-search-input"
                                    placeholder={`Search ${openConnectGroupPrompt.groups.length} groups...`}
                                    aria-label="Filter OpenConnect groups"
                                    value={query}
                                    onChange={e => setQuery(e.target.value)}
                                />
                            </div>
                        )}

                        <fieldset className="oc-group-list">
                            <legend className="sr-only">OpenConnect server groups</legend>
                            {filteredGroups.length === 0 ? (
                                <p className="oc-group-empty">No matching groups found.</p>
                            ) : (
                                filteredGroups.map((group, idx) => {
                                    const checked = activeGroup?.value === group.value
                                    return (
                                        <label
                                            key={`${group.value}:${idx}`}
                                            className={`oc-group-item${checked ? ' selected' : ''}`}
                                            onDoubleClick={() => submitGroup(group)}
                                        >
                                            <input
                                                type="radio"
                                                name="openconnect-group"
                                                value={group.value}
                                                checked={checked}
                                                autoFocus={openConnectGroupPrompt.groups.length <= 6 && checked}
                                                onChange={() => setSelectedValue(group.value)}
                                            />
                                            <span className="oc-group-item-label">{group.label}</span>
                                        </label>
                                    )
                                })
                            )}
                        </fieldset>
                    </div>

                    <div className="modal-footer">
                        <button
                            type="button"
                            className="btn btn-secondary"
                            onClick={() => dialogRef.current?.close('cancel')}
                        >
                            Cancel
                        </button>
                        <button
                            type="submit"
                            value="confirm"
                            className="btn btn-primary"
                            disabled={!activeGroup}
                        >
                            Connect
                        </button>
                    </div>
                </form>
            )}
        </dialog>
    )
}
