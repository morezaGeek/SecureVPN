// Country detection, flag emoji utilities, and country metadata

const FLAG_EMOJI_REGEX = /[\u{1F1E6}-\u{1F1FF}]{2}/gu
const SINGLE_FLAG_EMOJI_REGEX = /[\u{1F1E6}-\u{1F1FF}]{2}/u

// Common country names (ISO 3166-1 alpha-2)
export const COUNTRY_NAMES: Record<string, string> = {
    US: 'United States',
    GB: 'United Kingdom',
    DE: 'Germany',
    FR: 'France',
    NL: 'Netherlands',
    CA: 'Canada',
    AU: 'Australia',
    JP: 'Japan',
    SG: 'Singapore',
    HK: 'Hong Kong',
    IR: 'Iran',
    TR: 'Turkey',
    AE: 'United Arab Emirates',
    RU: 'Russia',
    CH: 'Switzerland',
    SE: 'Sweden',
    NO: 'Norway',
    FI: 'Finland',
    IT: 'Italy',
    ES: 'Spain',
    BR: 'Brazil',
    IN: 'India',
    KR: 'South Korea',
    PL: 'Poland',
    CZ: 'Czech Republic',
    AT: 'Austria',
    BE: 'Belgium',
    DK: 'Denmark',
    IE: 'Ireland',
    UA: 'Ukraine',
    GE: 'Georgia',
    AM: 'Armenia',
    RO: 'Romania',
    BG: 'Bulgaria',
    HU: 'Hungary',
    GR: 'Greece',
    PT: 'Portugal',
    TW: 'Taiwan',
    SK: 'Slovakia',
    LT: 'Lithuania',
    LV: 'Latvia',
    EE: 'Estonia',
    IS: 'Iceland',
    LU: 'Luxembourg',
    MD: 'Moldova',
    KZ: 'Kazakhstan',
    AZ: 'Azerbaijan',
    IL: 'Israel',
    MX: 'Mexico',
    AR: 'Argentina',
    ZA: 'South Africa',
    ID: 'Indonesia',
    MY: 'Malaysia',
    TH: 'Thailand',
    VN: 'Vietnam',
}

const VALID_COUNTRY_CODES = new Set<string>([...Object.keys(COUNTRY_NAMES), 'UK'])

// 2-letter ISO codes that collide with common lowercase English words;
// only match these as tokens when UPPERCASE or followed by digits/separators.
const AMBIGUOUS_LOWERCASE_CODES = new Set(['IN', 'IT', 'IS', 'NO', 'AM', 'AT', 'BE', 'MY', 'ID', 'US'])

// Keyword patterns (country names, cities, regions, and Persian names) -> ISO alpha-2
const KEYWORD_TO_COUNTRY: Array<[RegExp, string]> = [
    [/(?:^|[^a-z])(germany|deutschland|frankfurt|berlin|munich|münchen|nuremberg|nürnberg|falkenstein|düsseldorf|hamburg|hesse|hessen)(?:$|[^a-z])|آلمان|فرانکفورت/i, 'DE'],
    [/(?:^|[^a-z])(netherlands|holland|amsterdam|rotterdam|utrecht|haarlem|dronten)(?:$|[^a-z])|هلند|آمستردام/i, 'NL'],
    [/(?:^|[^a-z])(france|paris|marseille|strasbourg|roubaix|gravelines|lyon)(?:$|[^a-z])|فرانسه|پاریس/i, 'FR'],
    [/(?:^|[^a-z])(united[\s_-]*kingdom|great[\s_-]*britain|britain|england|london|manchester|edinburgh|coventry|maidenhead)(?:$|[^a-z])|انگلیس|انگلستان|لندن|بریتانیا/i, 'GB'],
    [/(?:^|[^a-z])(united[\s_-]*states|usa|america|new[\s_-]*york|los[\s_-]*angeles|dallas|miami|seattle|chicago|ashburn|atlanta|san[\s_-]*jose|silicon[\s_-]*valley|virginia|texas|california|phoenix|buffalo|denver)(?:$|[^a-z])|آمریکا|امریکا/i, 'US'],
    [/(?:^|[^a-z])(finland|helsinki|tuusula|espoo)(?:$|[^a-z])|فنلاند|هلسینکی/i, 'FI'],
    [/(?:^|[^a-z])(sweden|stockholm|gothenburg|malmö)(?:$|[^a-z])|سوئد|استکهلم/i, 'SE'],
    [/(?:^|[^a-z])(switzerland|zurich|zürich|geneva|basel|bern)(?:$|[^a-z])|سوئیس|زوریخ/i, 'CH'],
    [/(?:^|[^a-z])(turkey|türkiye|turkiye|istanbul|ankara|izmir)(?:$|[^a-z])|ترکیه|استانبول/i, 'TR'],
    [/(?:^|[^a-z])(united[\s_-]*arab[\s_-]*emirates|uae|dubai|fujairah|abu[\s_-]*dhabi)(?:$|[^a-z])|امارات|دبی/i, 'AE'],
    [/(?:^|[^a-z])(canada|toronto|montreal|vancouver|beauharnois|quebec)(?:$|[^a-z])|کانادا|تورنتو/i, 'CA'],
    [/(?:^|[^a-z])(japan|tokyo|osaka|yokohama)(?:$|[^a-z])|ژاپن|توکیو/i, 'JP'],
    [/(?:^|[^a-z])(singapore)(?:$|[^a-z])|سنگاپور/i, 'SG'],
    [/(?:^|[^a-z])(hong[\s_-]*kong)(?:$|[^a-z])|هنگ[\s‌]*کنگ/i, 'HK'],
    [/(?:^|[^a-z])(australia|sydney|melbourne|brisbane|perth)(?:$|[^a-z])|استرالیا|سیدنی/i, 'AU'],
    [/(?:^|[^a-z])(austria|vienna|wien)(?:$|[^a-z])|اتریش|وین/i, 'AT'],
    [/(?:^|[^a-z])(poland|warsaw|krakow|gdansk)(?:$|[^a-z])|لهستان|ورشو/i, 'PL'],
    [/(?:^|[^a-z])(italy|italia|milan|milano|rome|roma|palermo)(?:$|[^a-z])|ایتالیا|میلان/i, 'IT'],
    [/(?:^|[^a-z])(spain|españa|madrid|barcelona)(?:$|[^a-z])|اسپانیا|مادرید/i, 'ES'],
    [/(?:^|[^a-z])(russia|moscow|saint[\s_-]*petersburg|novosibirsk)(?:$|[^a-z])|روسیه|مسکو/i, 'RU'],
    [/(?:^|[^a-z])(ukraine|kyiv|kiev|kharkiv|odesa)(?:$|[^a-z])|اوکراین/i, 'UA'],
    [/(?:^|[^a-z])(georgia|tbilisi)(?:$|[^a-z])|گرجستان/i, 'GE'],
    [/(?:^|[^a-z])(armenia|yerevan)(?:$|[^a-z])|ارمنستان/i, 'AM'],
    [/(?:^|[^a-z])(ireland|dublin)(?:$|[^a-z])|ایرلند/i, 'IE'],
    [/(?:^|[^a-z])(norway|oslo)(?:$|[^a-z])|نروژ/i, 'NO'],
    [/(?:^|[^a-z])(denmark|copenhagen)(?:$|[^a-z])|دانمارک/i, 'DK'],
    [/(?:^|[^a-z])(belgium|brussels|antwerp)(?:$|[^a-z])|بلژیک/i, 'BE'],
    [/(?:^|[^a-z])(czechia|czech|prague|praha)(?:$|[^a-z])|جمهوری[\s‌]*چک|پراگ/i, 'CZ'],
    [/(?:^|[^a-z])(romania|bucharest)(?:$|[^a-z])|رومانی/i, 'RO'],
    [/(?:^|[^a-z])(bulgaria|sofia)(?:$|[^a-z])|بلغارستان/i, 'BG'],
    [/(?:^|[^a-z])(hungary|budapest)(?:$|[^a-z])|مجارستان/i, 'HU'],
    [/(?:^|[^a-z])(greece|athens)(?:$|[^a-z])|یونان/i, 'GR'],
    [/(?:^|[^a-z])(portugal|lisbon|porto)(?:$|[^a-z])|پرتغال/i, 'PT'],
    [/(?:^|[^a-z])(brazil|sao[\s_-]*paulo|rio[\s_-]*de[\s_-]*janeiro)(?:$|[^a-z])|برزیل/i, 'BR'],
    [/(?:^|[^a-z])(india|mumbai|bangalore|bengaluru|chennai|delhi|hyderabad)(?:$|[^a-z])|هند/i, 'IN'],
    [/(?:^|[^a-z])(south[\s_-]*korea|korea|seoul)(?:$|[^a-z])|کره[\s‌]*جنوبی|سئول/i, 'KR'],
    [/(?:^|[^a-z])(taiwan|taipei)(?:$|[^a-z])|تایوان/i, 'TW'],
    [/(?:^|[^a-z])(slovakia|bratislava)(?:$|[^a-z])|اسلواکی/i, 'SK'],
    [/(?:^|[^a-z])(lithuania|vilnius)(?:$|[^a-z])|لیتوانی/i, 'LT'],
    [/(?:^|[^a-z])(latvia|riga)(?:$|[^a-z])|لتونی/i, 'LV'],
    [/(?:^|[^a-z])(estonia|tallinn)(?:$|[^a-z])|استونی/i, 'EE'],
    [/(?:^|[^a-z])(iceland|reykjavik)(?:$|[^a-z])|ایسلند/i, 'IS'],
    [/(?:^|[^a-z])(luxembourg)(?:$|[^a-z])|لوکزامبورگ/i, 'LU'],
    [/(?:^|[^a-z])(moldova|chisinau)(?:$|[^a-z])|مولداوی/i, 'MD'],
    [/(?:^|[^a-z])(kazakhstan|almaty|astana)(?:$|[^a-z])|قزاقستان/i, 'KZ'],
    [/(?:^|[^a-z])(azerbaijan|baku)(?:$|[^a-z])|آذربایجان/i, 'AZ'],
    [/(?:^|[^a-z])(israel|tel[\s_-]*aviv)(?:$|[^a-z])|اسرائیل/i, 'IL'],
    [/(?:^|[^a-z])(mexico)(?:$|[^a-z])|مکزیک/i, 'MX'],
    [/(?:^|[^a-z])(argentina|buenos[\s_-]*aires)(?:$|[^a-z])|آرژانتین/i, 'AR'],
    [/(?:^|[^a-z])(south[\s_-]*africa|johannesburg|cape[\s_-]*town)(?:$|[^a-z])|آفریقای[\s‌]*جنوبی/i, 'ZA'],
    [/(?:^|[^a-z])(indonesia|jakarta)(?:$|[^a-z])|اندونزی/i, 'ID'],
    [/(?:^|[^a-z])(malaysia|kuala[\s_-]*lumpur)(?:$|[^a-z])|مالزی/i, 'MY'],
    [/(?:^|[^a-z])(thailand|bangkok)(?:$|[^a-z])|تایلند/i, 'TH'],
    [/(?:^|[^a-z])(vietnam|hanoi|ho[\s_-]*chi[\s_-]*minh)(?:$|[^a-z])|ویتنام/i, 'VN'],
    [/(?:^|[^a-z])(iran|tehran)(?:$|[^a-z])|ایران|تهران/i, 'IR'],
]

export function normalizeCountryCode(code?: string): string {
    if (!code) return ''
    const upper = code.trim().toUpperCase()
    if (upper === 'UK') return 'GB'
    return VALID_COUNTRY_CODES.has(upper) ? upper : ''
}

export function extractFlagEmojiCode(text?: string): string {
    if (!text) return ''
    const match = text.match(SINGLE_FLAG_EMOJI_REGEX)
    if (!match) return ''
    const code = [...match[0]]
        .map(char => String.fromCodePoint(char.codePointAt(0)! - 127397))
        .join('')
    return normalizeCountryCode(code)
}

function extractIsoCodeFromText(text: string): string {
    // 1. Numbered/suffixed tokens like DE2, FR-1, NL_02, UK3, US1 (very common in VPN configs)
    const numberedRegex = /(?:^|[\s|,.;:()[\]{}\-_/#@])([A-Za-z]{2})(?:[\s\-_]*\d+)(?=$|[\s|,.;:()[\]{}\-_/#@])/g
    for (const match of text.matchAll(numberedRegex)) {
        const raw = match[1]
        const upper = raw.toUpperCase()
        if (!VALID_COUNTRY_CODES.has(upper)) continue
        if (AMBIGUOUS_LOWERCASE_CODES.has(upper) && raw !== upper) continue
        return normalizeCountryCode(upper)
    }

    // 2. Standalone 2-letter uppercase tokens like "DE", "Frankfurt am Main, Hesse, DE | Name", "[NL]"
    const standaloneUpperRegex = /(?:^|[\s|,.;:()[\]{}\-_/#@])([A-Z]{2})(?=$|[\s|,.;:()[\]{}\-_/#@])/g
    for (const match of text.matchAll(standaloneUpperRegex)) {
        const upper = match[1]
        if (VALID_COUNTRY_CODES.has(upper)) {
            return normalizeCountryCode(upper)
        }
    }

    return ''
}

function extractIsoCodeFromHost(host?: string): string {
    if (!host) return ''
    const cleaned = host.trim().toLowerCase()
    if (!cleaned || /^\d+\.\d+\.\d+\.\d+$/.test(cleaned) || cleaned.includes(':')) return ''
    const firstLabel = cleaned.split('.')[0] || ''
    // Match host prefixes like de.example.com, nl2.example.com, uk-1.example.com
    const match = firstLabel.match(/^([a-z]{2})(?:\d+|-\d+)?$/)
    if (match) {
        const upper = match[1].toUpperCase()
        if (VALID_COUNTRY_CODES.has(upper) && !AMBIGUOUS_LOWERCASE_CODES.has(upper)) {
            return normalizeCountryCode(upper)
        }
    }
    return ''
}

/**
 * Smart country parser for VPN profiles.
 * Resolves ISO 3166-1 alpha-2 country code from:
 * 1) Explicit countryCode field
 * 2) Regional-indicator flag emoji anywhere in name (e.g. "🇩🇪 DE2", "سرور 🇩🇪")
 * 3) Country / city / region keywords (e.g. "Frankfurt am Main, Hesse, DE", "United-Kingdom", "Netherlands")
 * 4) ISO code tokens including numbered variants (e.g. "DE2", "FR2", "NL2", "UK-1")
 * 5) Optional hostname prefix fallback (e.g. "uk.example.com", "nl.example.com")
 */
export function detectCountryCode(name?: string, explicitCode?: string, serverAddress?: string): string {
    const explicit = normalizeCountryCode(explicitCode)
    if (explicit) return explicit

    const rawName = (name || '').trim()
    if (rawName) {
        const fromEmoji = extractFlagEmojiCode(rawName)
        if (fromEmoji) return fromEmoji

        for (const [pattern, code] of KEYWORD_TO_COUNTRY) {
            if (pattern.test(rawName)) return code
        }

        const fromToken = extractIsoCodeFromText(rawName)
        if (fromToken) return fromToken
    }

    return extractIsoCodeFromHost(serverAddress)
}

/**
 * Strips Unicode regional-indicator flag emojis (which Windows renders as plain
 * two-letter text like "DE" next to our circular SVG flag) while preserving
 * the rest of the profile display name.
 */
export function stripFlagEmojis(name?: string): string {
    if (!name) return ''
    const cleaned = name
        .replace(FLAG_EMOJI_REGEX, '')
        .replace(/\s{2,}/g, ' ')
        .trim()
    return cleaned || name.trim()
}

export function countryCodeToFlag(countryCode: string): string {
    const code = normalizeCountryCode(countryCode)
    if (!code || code.length !== 2) {
        return '🌍'
    }

    const offset = 127397
    return String.fromCodePoint(
        code.charCodeAt(0) + offset,
        code.charCodeAt(1) + offset
    )
}

export function getCountryName(countryCode: string): string {
    if (!countryCode) return ''
    const code = normalizeCountryCode(countryCode) || countryCode.toUpperCase()
    return COUNTRY_NAMES[code] || countryCode
}
