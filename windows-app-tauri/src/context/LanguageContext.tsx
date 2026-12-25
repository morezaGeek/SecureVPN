import React, { createContext, useContext, useEffect, useMemo, useState } from 'react'
import { TRANSLATIONS, type AppLanguage } from '../i18n/translations'

interface LanguageContextValue {
    language: AppLanguage
    isRtl: boolean
    setLanguage: (lang: AppLanguage) => void
    t: (key: string) => string
}

const LanguageContext = createContext<LanguageContextValue>({
    language: 'en',
    isRtl: false,
    setLanguage: () => {},
    t: (key) => TRANSLATIONS.en[key] ?? key
})

export function LanguageProvider({ children }: { children: React.ReactNode }) {
    const [language, setLanguageState] = useState<AppLanguage>(() => {
        try {
            const saved = localStorage.getItem('vpn-language')
            return saved === 'fa' ? 'fa' : 'en'
        } catch {
            return 'en'
        }
    })

    const isRtl = language === 'fa'

    useEffect(() => {
        try {
            localStorage.setItem('vpn-language', language)
        } catch {
            // Storage unavailable
        }
        if (typeof document !== 'undefined' && document.documentElement) {
            document.documentElement.lang = language
            document.documentElement.dir = isRtl ? 'rtl' : 'ltr'
        }
    }, [language, isRtl])

    const value = useMemo<LanguageContextValue>(() => ({
        language,
        isRtl,
        setLanguage: (lang) => setLanguageState(lang),
        t: (key) => TRANSLATIONS[language][key] ?? TRANSLATIONS.en[key] ?? key
    }), [language, isRtl])

    return <LanguageContext.Provider value={value}>{children}</LanguageContext.Provider>
}

export function useLanguage() {
    return useContext(LanguageContext)
}
