// Crisp circular SVG Flag components for countries
// Inline SVGs guarantee reliable, sharp rendering across all Windows versions

import React from 'react'
import { COUNTRY_NAMES, normalizeCountryCode } from '../utils/flags'

interface FlagProps {
    size?: number
    className?: string
}

export interface FlagOptions {
    circular?: boolean
    className?: string
}

const svgProps = (className?: string) => ({
    width: '100%',
    height: '100%',
    preserveAspectRatio: 'xMidYMid slice' as const,
    className,
    'aria-hidden': true as const,
})

// Germany Flag
export const FlagDE = ({ className }: FlagProps) => (
    <svg viewBox="0 0 3 3" {...svgProps(className)}>
        <rect width="3" height="1" y="0" fill="#111111" />
        <rect width="3" height="1" y="1" fill="#DD0000" />
        <rect width="3" height="1" y="2" fill="#FFCE00" />
    </svg>
)

// United States Flag (balanced circular framing)
export const FlagUS = ({ className }: FlagProps) => (
    <svg viewBox="0 0 100 100" {...svgProps(className)}>
        <rect width="100" height="100" fill="#B22234" />
        <g fill="#fff">
            {[1, 3, 5, 7, 9, 11].map(i => (
                <rect key={i} y={i * 7.69} width="100" height="7.69" />
            ))}
        </g>
        <rect width="54" height="53.85" fill="#3C3B6E" />
        <g fill="#fff">
            {[10, 22, 34, 46].map(x => (
                <React.Fragment key={x}>
                    <circle cx={x} cy="11" r="2.6" />
                    <circle cx={x} cy="27" r="2.6" />
                    <circle cx={x} cy="43" r="2.6" />
                </React.Fragment>
            ))}
            {[16, 28, 40].map(x => (
                <React.Fragment key={x}>
                    <circle cx={x} cy="19" r="2.6" />
                    <circle cx={x} cy="35" r="2.6" />
                </React.Fragment>
            ))}
        </g>
    </svg>
)

// United Kingdom Flag (centered Union Jack for circles)
export const FlagGB = ({ className }: FlagProps) => (
    <svg viewBox="0 0 60 60" {...svgProps(className)}>
        <rect width="60" height="60" fill="#012169" />
        <path d="M0,0 L60,60 M60,0 L0,60" stroke="#fff" strokeWidth="11" />
        <path d="M0,0 L60,60 M60,0 L0,60" stroke="#C8102E" strokeWidth="4.5" />
        <path d="M30,0 V60 M0,30 H60" stroke="#fff" strokeWidth="16" />
        <path d="M30,0 V60 M0,30 H60" stroke="#C8102E" strokeWidth="9.5" />
    </svg>
)

// France Flag
export const FlagFR = ({ className }: FlagProps) => (
    <svg viewBox="0 0 3 3" {...svgProps(className)}>
        <rect width="1" height="3" x="0" fill="#002395" />
        <rect width="1" height="3" x="1" fill="#fff" />
        <rect width="1" height="3" x="2" fill="#ED2939" />
    </svg>
)

// Netherlands Flag
export const FlagNL = ({ className }: FlagProps) => (
    <svg viewBox="0 0 3 3" {...svgProps(className)}>
        <rect width="3" height="1" y="0" fill="#AE1C28" />
        <rect width="3" height="1" y="1" fill="#fff" />
        <rect width="3" height="1" y="2" fill="#21468B" />
    </svg>
)

// Canada Flag
export const FlagCA = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="64" fill="#fff" />
        <rect width="16" height="64" x="0" fill="#D80621" />
        <rect width="16" height="64" x="48" fill="#D80621" />
        <path
            fill="#D80621"
            d="M32 14l-2.6 8.2-4.6-2.4 1.6 7.4-5.4-1.2 1.8 3.2-3.4 2.2 6.8 3.6-1 3.2h5.8v7h2v-7h5.8l-1-3.2 6.8-3.6-3.4-2.2 1.8-3.2-5.4 1.2 1.6-7.4-4.6 2.4z"
        />
    </svg>
)

// Japan Flag
export const FlagJP = ({ className }: FlagProps) => (
    <svg viewBox="0 0 32 32" {...svgProps(className)}>
        <rect width="32" height="32" fill="#fff" />
        <circle cx="16" cy="16" r="8.5" fill="#BC002D" />
    </svg>
)

// Australia Flag
export const FlagAU = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="64" fill="#00008B" />
        <rect width="34" height="32" fill="#012169" />
        <path d="M0,0 L34,32 M34,0 L0,32" stroke="#fff" strokeWidth="5.5" />
        <path d="M0,0 L34,32 M34,0 L0,32" stroke="#C8102E" strokeWidth="2.5" />
        <path d="M17,0 V32 M0,16 H34" stroke="#fff" strokeWidth="8.5" />
        <path d="M17,0 V32 M0,16 H34" stroke="#C8102E" strokeWidth="5" />
        <g fill="#fff">
            <circle cx="17" cy="48" r="4" />
            <circle cx="48" cy="20" r="2.8" />
            <circle cx="53" cy="34" r="2.6" />
            <circle cx="44" cy="40" r="2.4" />
            <circle cx="48" cy="52" r="2.8" />
        </g>
    </svg>
)

// Singapore Flag
export const FlagSG = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="32" y="0" fill="#ED2939" />
        <rect width="64" height="32" y="32" fill="#fff" />
        <circle cx="23" cy="17" r="9.5" fill="#fff" />
        <circle cx="26.5" cy="17" r="8.5" fill="#ED2939" />
        <g fill="#fff">
            <circle cx="33" cy="11" r="1.8" />
            <circle cx="38" cy="15" r="1.8" />
            <circle cx="36" cy="22" r="1.8" />
            <circle cx="29" cy="22" r="1.8" />
            <circle cx="28" cy="15" r="1.8" />
        </g>
    </svg>
)

// Hong Kong Flag
export const FlagHK = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="64" fill="#DE2910" />
        <g fill="#fff" transform="translate(32,32)">
            {[0, 72, 144, 216, 288].map(deg => (
                <ellipse key={deg} cy="-11" rx="4.5" ry="9.5" transform={`rotate(${deg})`} />
            ))}
        </g>
    </svg>
)

// Iran Flag
export const FlagIR = ({ className }: FlagProps) => (
    <svg viewBox="0 0 60 60" {...svgProps(className)}>
        <rect width="60" height="20" y="0" fill="#239F40" />
        <rect width="60" height="20" y="20" fill="#fff" />
        <rect width="60" height="20" y="40" fill="#DA0000" />
        <circle cx="30" cy="30" r="6" fill="none" stroke="#DA0000" strokeWidth="2.4" />
        <rect x="28.8" y="23" width="2.4" height="14" fill="#DA0000" rx="1" />
    </svg>
)

// Turkey Flag
export const FlagTR = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="64" fill="#E30A17" />
        <circle cx="26" cy="32" r="14" fill="#fff" />
        <circle cx="29.5" cy="32" r="11.2" fill="#E30A17" />
        <polygon
            points="44,32 47.6,34.6 46.2,30.4 49.8,27.8 45.4,27.8 44,23.6 42.6,27.8 38.2,27.8 41.8,30.4 40.4,34.6"
            fill="#fff"
        />
    </svg>
)

// UAE Flag
export const FlagAE = ({ className }: FlagProps) => (
    <svg viewBox="0 0 60 60" {...svgProps(className)}>
        <rect width="60" height="20" y="0" fill="#00732F" />
        <rect width="60" height="20" y="20" fill="#fff" />
        <rect width="60" height="20" y="40" fill="#111111" />
        <rect width="18" height="60" x="0" fill="#FF0000" />
    </svg>
)

// Russia Flag
export const FlagRU = ({ className }: FlagProps) => (
    <svg viewBox="0 0 3 3" {...svgProps(className)}>
        <rect width="3" height="1" y="0" fill="#fff" />
        <rect width="3" height="1" y="1" fill="#0039A6" />
        <rect width="3" height="1" y="2" fill="#D52B1E" />
    </svg>
)

// Switzerland Flag
export const FlagCH = ({ className }: FlagProps) => (
    <svg viewBox="0 0 32 32" {...svgProps(className)}>
        <rect width="32" height="32" fill="#D52B1E" />
        <rect x="13" y="6" width="6" height="20" fill="#fff" />
        <rect x="6" y="13" width="20" height="6" fill="#fff" />
    </svg>
)

// Sweden Flag
export const FlagSE = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="64" fill="#006AA7" />
        <rect x="20" width="11" height="64" fill="#FECC00" />
        <rect y="26.5" width="64" height="11" fill="#FECC00" />
    </svg>
)

// Norway Flag
export const FlagNO = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="64" fill="#EF2B2D" />
        <rect x="19" width="14" height="64" fill="#fff" />
        <rect y="25" width="64" height="14" fill="#fff" />
        <rect x="22.5" width="7" height="64" fill="#002868" />
        <rect y="28.5" width="64" height="7" fill="#002868" />
    </svg>
)

// Finland Flag
export const FlagFI = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="64" fill="#fff" />
        <rect x="19" width="13" height="64" fill="#003580" />
        <rect y="25.5" width="64" height="13" fill="#003580" />
    </svg>
)

// Italy Flag
export const FlagIT = ({ className }: FlagProps) => (
    <svg viewBox="0 0 3 3" {...svgProps(className)}>
        <rect width="1" height="3" x="0" fill="#009246" />
        <rect width="1" height="3" x="1" fill="#fff" />
        <rect width="1" height="3" x="2" fill="#CE2B37" />
    </svg>
)

// Spain Flag
export const FlagES = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="16" y="0" fill="#AA151B" />
        <rect width="64" height="32" y="16" fill="#F1BF00" />
        <rect width="64" height="16" y="48" fill="#AA151B" />
    </svg>
)

// Brazil Flag
export const FlagBR = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="64" fill="#009B3A" />
        <polygon points="32,10 56,32 32,54 8,32" fill="#FEDF00" />
        <circle cx="32" cy="32" r="12" fill="#002776" />
        <path d="M21,29 Q32,25 43,33" stroke="#fff" strokeWidth="2.5" fill="none" />
    </svg>
)

// India Flag
export const FlagIN = ({ className }: FlagProps) => (
    <svg viewBox="0 0 60 60" {...svgProps(className)}>
        <rect width="60" height="20" y="0" fill="#FF9933" />
        <rect width="60" height="20" y="20" fill="#fff" />
        <rect width="60" height="20" y="40" fill="#138808" />
        <circle cx="30" cy="30" r="6.5" stroke="#000080" strokeWidth="2" fill="none" />
        <circle cx="30" cy="30" r="1.8" fill="#000080" />
    </svg>
)

// South Korea Flag
export const FlagKR = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="64" fill="#fff" />
        <circle cx="32" cy="32" r="14" fill="#C60C30" />
        <path d="M32,18 A14,14 0 0,1 32,46 A7,7 0 0,1 32,32 A7,7 0 0,0 32,18" fill="#003478" />
    </svg>
)

// Poland Flag
export const FlagPL = ({ className }: FlagProps) => (
    <svg viewBox="0 0 2 2" {...svgProps(className)}>
        <rect width="2" height="1" y="0" fill="#fff" />
        <rect width="2" height="1" y="1" fill="#DC143C" />
    </svg>
)

// Czech Republic Flag
export const FlagCZ = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="32" y="0" fill="#fff" />
        <rect width="64" height="32" y="32" fill="#D7141A" />
        <polygon points="0,0 34,32 0,64" fill="#11457E" />
    </svg>
)

// Austria Flag
export const FlagAT = ({ className }: FlagProps) => (
    <svg viewBox="0 0 3 3" {...svgProps(className)}>
        <rect width="3" height="1" y="0" fill="#ED2939" />
        <rect width="3" height="1" y="1" fill="#fff" />
        <rect width="3" height="1" y="2" fill="#ED2939" />
    </svg>
)

// Belgium Flag
export const FlagBE = ({ className }: FlagProps) => (
    <svg viewBox="0 0 3 3" {...svgProps(className)}>
        <rect width="1" height="3" x="0" fill="#111111" />
        <rect width="1" height="3" x="1" fill="#FFD90C" />
        <rect width="1" height="3" x="2" fill="#F31830" />
    </svg>
)

// Denmark Flag
export const FlagDK = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="64" fill="#C8102E" />
        <rect x="20" width="9.5" height="64" fill="#fff" />
        <rect y="27.25" width="64" height="9.5" fill="#fff" />
    </svg>
)

// Ireland Flag
export const FlagIE = ({ className }: FlagProps) => (
    <svg viewBox="0 0 3 3" {...svgProps(className)}>
        <rect width="1" height="3" x="0" fill="#169B62" />
        <rect width="1" height="3" x="1" fill="#fff" />
        <rect width="1" height="3" x="2" fill="#FF883E" />
    </svg>
)

// Ukraine Flag
export const FlagUA = ({ className }: FlagProps) => (
    <svg viewBox="0 0 2 2" {...svgProps(className)}>
        <rect width="2" height="1" y="0" fill="#0057B7" />
        <rect width="2" height="1" y="1" fill="#FFD700" />
    </svg>
)

// Georgia Flag
export const FlagGE = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="64" fill="#fff" />
        <rect x="27" width="10" height="64" fill="#FF0000" />
        <rect y="27" width="64" height="10" fill="#FF0000" />
        <g fill="#FF0000">
            <rect x="14" y="10" width="3" height="10" /><rect x="10.5" y="13.5" width="10" height="3" />
            <rect x="47" y="10" width="3" height="10" /><rect x="43.5" y="13.5" width="10" height="3" />
            <rect x="14" y="44" width="3" height="10" /><rect x="10.5" y="47.5" width="10" height="3" />
            <rect x="47" y="44" width="3" height="10" /><rect x="43.5" y="47.5" width="10" height="3" />
        </g>
    </svg>
)

// Armenia Flag
export const FlagAM = ({ className }: FlagProps) => (
    <svg viewBox="0 0 3 3" {...svgProps(className)}>
        <rect width="3" height="1" y="0" fill="#D90012" />
        <rect width="3" height="1" y="1" fill="#0033A0" />
        <rect width="3" height="1" y="2" fill="#F2A800" />
    </svg>
)

// Romania Flag
export const FlagRO = ({ className }: FlagProps) => (
    <svg viewBox="0 0 3 3" {...svgProps(className)}>
        <rect width="1" height="3" x="0" fill="#002B7F" />
        <rect width="1" height="3" x="1" fill="#FCD116" />
        <rect width="1" height="3" x="2" fill="#CE1126" />
    </svg>
)

// Bulgaria Flag
export const FlagBG = ({ className }: FlagProps) => (
    <svg viewBox="0 0 3 3" {...svgProps(className)}>
        <rect width="3" height="1" y="0" fill="#fff" />
        <rect width="3" height="1" y="1" fill="#00966E" />
        <rect width="3" height="1" y="2" fill="#D62612" />
    </svg>
)

// Hungary Flag
export const FlagHU = ({ className }: FlagProps) => (
    <svg viewBox="0 0 3 3" {...svgProps(className)}>
        <rect width="3" height="1" y="0" fill="#CD2A3E" />
        <rect width="3" height="1" y="1" fill="#fff" />
        <rect width="3" height="1" y="2" fill="#436F4D" />
    </svg>
)

// Greece Flag
export const FlagGR = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="64" fill="#0D5EAF" />
        <g fill="#fff">
            {[1, 3, 5, 7].map(i => (
                <rect key={i} y={i * 7.11} width="64" height="7.11" />
            ))}
        </g>
        <rect width="32" height="35.55" fill="#0D5EAF" />
        <rect x="13" width="6.5" height="35.55" fill="#fff" />
        <rect y="14.5" width="32" height="6.5" fill="#fff" />
    </svg>
)

// Portugal Flag
export const FlagPT = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="26" height="64" x="0" fill="#006600" />
        <rect width="38" height="64" x="26" fill="#FF0000" />
        <circle cx="26" cy="32" r="10" fill="#FFCC00" />
        <rect x="22" y="27" width="8" height="10" rx="3" fill="#fff" stroke="#D80621" strokeWidth="2.5" />
    </svg>
)

// Taiwan Flag
export const FlagTW = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="64" fill="#FE0000" />
        <rect width="34" height="34" fill="#000095" />
        <circle cx="17" cy="17" r="7.5" fill="#fff" />
        <circle cx="17" cy="17" r="5" fill="#000095" />
        <circle cx="17" cy="17" r="4" fill="#fff" />
    </svg>
)

// Slovakia Flag
export const FlagSK = ({ className }: FlagProps) => (
    <svg viewBox="0 0 60 60" {...svgProps(className)}>
        <rect width="60" height="20" y="0" fill="#fff" />
        <rect width="60" height="20" y="20" fill="#0B4EA2" />
        <rect width="60" height="20" y="40" fill="#EE1C25" />
        <rect x="15" y="18" width="14" height="20" rx="5" fill="#EE1C25" stroke="#fff" strokeWidth="2" />
    </svg>
)

// Lithuania Flag
export const FlagLT = ({ className }: FlagProps) => (
    <svg viewBox="0 0 3 3" {...svgProps(className)}>
        <rect width="3" height="1" y="0" fill="#FDB913" />
        <rect width="3" height="1" y="1" fill="#006A44" />
        <rect width="3" height="1" y="2" fill="#C1272D" />
    </svg>
)

// Latvia Flag
export const FlagLV = ({ className }: FlagProps) => (
    <svg viewBox="0 0 5 5" {...svgProps(className)}>
        <rect width="5" height="2" y="0" fill="#9E3039" />
        <rect width="5" height="1" y="2" fill="#fff" />
        <rect width="5" height="2" y="3" fill="#9E3039" />
    </svg>
)

// Estonia Flag
export const FlagEE = ({ className }: FlagProps) => (
    <svg viewBox="0 0 3 3" {...svgProps(className)}>
        <rect width="3" height="1" y="0" fill="#0072CE" />
        <rect width="3" height="1" y="1" fill="#111111" />
        <rect width="3" height="1" y="2" fill="#fff" />
    </svg>
)

// Iceland Flag
export const FlagIS = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="64" fill="#02529C" />
        <rect x="19" width="14" height="64" fill="#fff" />
        <rect y="25" width="64" height="14" fill="#fff" />
        <rect x="22.5" width="7" height="64" fill="#DC1E35" />
        <rect y="28.5" width="64" height="7" fill="#DC1E35" />
    </svg>
)

// Luxembourg Flag
export const FlagLU = ({ className }: FlagProps) => (
    <svg viewBox="0 0 3 3" {...svgProps(className)}>
        <rect width="3" height="1" y="0" fill="#EF3340" />
        <rect width="3" height="1" y="1" fill="#fff" />
        <rect width="3" height="1" y="2" fill="#00A1DE" />
    </svg>
)

// Moldova Flag
export const FlagMD = ({ className }: FlagProps) => (
    <svg viewBox="0 0 3 3" {...svgProps(className)}>
        <rect width="1" height="3" x="0" fill="#0046AE" />
        <rect width="1" height="3" x="1" fill="#FFD200" />
        <rect width="1" height="3" x="2" fill="#CC092F" />
        <circle cx="1.5" cy="1.5" r="0.32" fill="#8D5524" />
    </svg>
)

// Kazakhstan Flag
export const FlagKZ = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="64" fill="#00AFCA" />
        <circle cx="32" cy="30" r="10" fill="#FEC50C" />
        <path d="M18,45 Q32,39 46,45 Q32,49 18,45 Z" fill="#FEC50C" />
    </svg>
)

// Azerbaijan Flag
export const FlagAZ = ({ className }: FlagProps) => (
    <svg viewBox="0 0 60 60" {...svgProps(className)}>
        <rect width="60" height="20" y="0" fill="#00B5E2" />
        <rect width="60" height="20" y="20" fill="#EF3340" />
        <rect width="60" height="20" y="40" fill="#509E2F" />
        <circle cx="28" cy="30" r="6" fill="#fff" />
        <circle cx="30" cy="30" r="4.8" fill="#EF3340" />
        <circle cx="35" cy="30" r="2.2" fill="#fff" />
    </svg>
)

// Israel Flag
export const FlagIL = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="64" fill="#fff" />
        <rect y="8" width="64" height="8" fill="#0038B8" />
        <rect y="48" width="64" height="8" fill="#0038B8" />
        <polygon points="32,21 41,37 23,37" fill="none" stroke="#0038B8" strokeWidth="2.5" />
        <polygon points="32,43 41,27 23,27" fill="none" stroke="#0038B8" strokeWidth="2.5" />
    </svg>
)

// Mexico Flag
export const FlagMX = ({ className }: FlagProps) => (
    <svg viewBox="0 0 3 3" {...svgProps(className)}>
        <rect width="1" height="3" x="0" fill="#006847" />
        <rect width="1" height="3" x="1" fill="#fff" />
        <rect width="1" height="3" x="2" fill="#CE1126" />
        <circle cx="1.5" cy="1.5" r="0.32" fill="#8C5A2B" />
    </svg>
)

// Argentina Flag
export const FlagAR = ({ className }: FlagProps) => (
    <svg viewBox="0 0 60 60" {...svgProps(className)}>
        <rect width="60" height="20" y="0" fill="#74ACDF" />
        <rect width="60" height="20" y="20" fill="#fff" />
        <rect width="60" height="20" y="40" fill="#74ACDF" />
        <circle cx="30" cy="30" r="5.5" fill="#F6B40E" />
    </svg>
)

// South Africa Flag
export const FlagZA = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="32" y="0" fill="#E03C31" />
        <rect width="64" height="32" y="32" fill="#001489" />
        <path d="M0,0 L28,32 L0,64" fill="#111111" stroke="#FFB81C" strokeWidth="6" />
        <path d="M0,6 L24,32 L0,58 M24,32 H64" fill="none" stroke="#fff" strokeWidth="14" />
        <path d="M0,6 L24,32 L0,58 M24,32 H64" fill="none" stroke="#007749" strokeWidth="9" />
    </svg>
)

// Indonesia Flag
export const FlagID = ({ className }: FlagProps) => (
    <svg viewBox="0 0 2 2" {...svgProps(className)}>
        <rect width="2" height="1" y="0" fill="#CE1126" />
        <rect width="2" height="1" y="1" fill="#fff" />
    </svg>
)

// Malaysia Flag
export const FlagMY = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="64" fill="#CC0001" />
        <g fill="#fff">
            {[1, 3, 5, 7, 9, 11].map(i => (
                <rect key={i} y={i * 5.33} width="64" height="5.33" />
            ))}
        </g>
        <rect width="34" height="34" fill="#010066" />
        <circle cx="16" cy="17" r="9" fill="#FFCC00" />
        <circle cx="19" cy="17" r="7.5" fill="#010066" />
        <circle cx="24" cy="17" r="4" fill="#FFCC00" />
    </svg>
)

// Thailand Flag
export const FlagTH = ({ className }: FlagProps) => (
    <svg viewBox="0 0 6 6" {...svgProps(className)}>
        <rect width="6" height="1" y="0" fill="#A51931" />
        <rect width="6" height="1" y="1" fill="#fff" />
        <rect width="6" height="2" y="2" fill="#2D2A4A" />
        <rect width="6" height="1" y="4" fill="#fff" />
        <rect width="6" height="1" y="5" fill="#A51931" />
    </svg>
)

// Vietnam Flag
export const FlagVN = ({ className }: FlagProps) => (
    <svg viewBox="0 0 64 64" {...svgProps(className)}>
        <rect width="64" height="64" fill="#DA251D" />
        <polygon
            points="32,16 36.2,28.8 49.6,28.8 38.8,36.8 42.8,49.6 32,41.8 21.2,49.6 25.2,36.8 14.4,28.8 27.8,28.8"
            fill="#FFFF00"
        />
    </svg>
)

// Globe fallback
export const FlagGlobe = ({ size = 24, className }: FlagProps) => (
    <svg
        width={size}
        height={size}
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.8"
        className={className}
        aria-hidden="true"
    >
        <circle cx="12" cy="12" r="10" />
        <path d="M2 12h20M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z" />
    </svg>
)

const flagComponents: Record<string, React.FC<FlagProps>> = {
    DE: FlagDE,
    US: FlagUS,
    GB: FlagGB,
    UK: FlagGB,
    FR: FlagFR,
    NL: FlagNL,
    CA: FlagCA,
    AU: FlagAU,
    JP: FlagJP,
    SG: FlagSG,
    HK: FlagHK,
    IR: FlagIR,
    TR: FlagTR,
    AE: FlagAE,
    RU: FlagRU,
    CH: FlagCH,
    SE: FlagSE,
    NO: FlagNO,
    FI: FlagFI,
    IT: FlagIT,
    ES: FlagES,
    BR: FlagBR,
    IN: FlagIN,
    KR: FlagKR,
    PL: FlagPL,
    CZ: FlagCZ,
    AT: FlagAT,
    BE: FlagBE,
    DK: FlagDK,
    IE: FlagIE,
    UA: FlagUA,
    GE: FlagGE,
    AM: FlagAM,
    RO: FlagRO,
    BG: FlagBG,
    HU: FlagHU,
    GR: FlagGR,
    PT: FlagPT,
    TW: FlagTW,
    SK: FlagSK,
    LT: FlagLT,
    LV: FlagLV,
    EE: FlagEE,
    IS: FlagIS,
    LU: FlagLU,
    MD: FlagMD,
    KZ: FlagKZ,
    AZ: FlagAZ,
    IL: FlagIL,
    MX: FlagMX,
    AR: FlagAR,
    ZA: FlagZA,
    ID: FlagID,
    MY: FlagMY,
    TH: FlagTH,
    VN: FlagVN,
}

export function hasFlagSvg(countryCode?: string): boolean {
    const code = normalizeCountryCode(countryCode)
    return Boolean(code && flagComponents[code])
}

/**
 * Renders a crisp circular country flag badge (or a circular globe fallback when unknown).
 */
export function getFlag(countryCode: string, size: number = 28, options: FlagOptions = {}): JSX.Element {
    const { circular = true, className = '' } = options
    const code = normalizeCountryCode(countryCode) || (countryCode?.toUpperCase() || '')
    const FlagComponent = flagComponents[code]

    if (!FlagComponent) {
        return (
            <span
                className={`country-flag-circle country-flag-fallback ${className}`.trim()}
                data-country-code=""
                style={{ width: size, height: size }}
                aria-hidden="true"
            >
                <FlagGlobe size={Math.round(size * 0.68)} />
            </span>
        )
    }

    if (!circular) {
        return (
            <span
                className={`country-flag-rect ${className}`.trim()}
                data-country-code={code}
                style={{ width: size, height: Math.round(size * 0.67) }}
                aria-hidden="true"
            >
                <FlagComponent size={size} />
            </span>
        )
    }

    return (
        <span
            className={`country-flag-circle ${className}`.trim()}
            data-country-code={code}
            style={{ width: size, height: size }}
            aria-hidden="true"
        >
            <FlagComponent size={size} />
        </span>
    )
}

export function getCountryName(countryCode: string): string {
    if (!countryCode) return ''
    const code = normalizeCountryCode(countryCode) || countryCode.toUpperCase()
    return COUNTRY_NAMES[code] || countryCode
}
