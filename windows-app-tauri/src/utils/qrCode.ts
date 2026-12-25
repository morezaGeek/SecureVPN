// Offline ISO/IEC 18004 QR Code encoder (Byte mode, Versions 1–40, EC Level L)
// Zero network requests — credentials and VPN links never leave the local device.

export interface QrMatrix {
    version: number
    size: number
    modules: boolean[][]
}

// Total codewords, EC codewords per block, and block count for Error Correction Level L (Versions 1..40)
const ECC_CODEWORDS_PER_BLOCK_L = [
    -1,
    7, 10, 15, 20, 26, 18, 20, 24, 30, 18,
    20, 24, 26, 30, 22, 24, 28, 30, 28, 28,
    28, 28, 30, 30, 26, 28, 30, 30, 30, 30,
    30, 30, 30, 30, 30, 30, 30, 30, 30, 30
]

const NUM_ERROR_CORRECTION_BLOCKS_L = [
    -1,
    1, 1, 1, 1, 1, 2, 2, 2, 2, 4,
    4, 4, 4, 4, 6, 6, 6, 6, 7, 8,
    8, 9, 9, 10, 12, 12, 12, 13, 14, 15,
    16, 17, 18, 19, 19, 20, 21, 22, 24, 25
]

function getNumRawDataModules(ver: number): number {
    let result = (16 * ver + 128) * ver + 64
    if (ver >= 2) {
        const numAlign = Math.floor(ver / 7) + 2
        result -= (25 * numAlign - 10) * numAlign - 55
        if (ver >= 7) result -= 36
    }
    return result
}

function getNumDataCodewords(ver: number): number {
    return (
        Math.floor(getNumRawDataModules(ver) / 8) -
        ECC_CODEWORDS_PER_BLOCK_L[ver] * NUM_ERROR_CORRECTION_BLOCKS_L[ver]
    )
}

function getAlignmentPatternPositions(ver: number): number[] {
    if (ver === 1) return []
    const numAlign = Math.floor(ver / 7) + 2
    const step = ver === 32 ? 26 : Math.ceil((ver * 4 + 4) / (numAlign * 2 - 2)) * 2
    const result: number[] = [6]
    for (let pos = ver * 4 + 10; result.length < numAlign; pos -= step) {
        result.splice(1, 0, pos)
    }
    return result
}

function reedSolomonMultiply(x: number, y: number): number {
    let z = 0
    for (let i = 7; i >= 0; i--) {
        z = (z << 1) ^ ((z >>> 7) * 0x11d)
        z ^= ((y >>> i) & 1) * x
    }
    return z
}

function reedSolomonComputeDivisor(degree: number): Uint8Array {
    const result = new Uint8Array(degree)
    result[degree - 1] = 1
    let root = 1
    for (let i = 0; i < degree; i++) {
        for (let j = 0; j < result.length; j++) {
            result[j] = reedSolomonMultiply(result[j], root)
            if (j + 1 < result.length) result[j] ^= result[j + 1]
        }
        root = reedSolomonMultiply(root, 0x02)
    }
    return result
}

function reedSolomonComputeRemainder(data: Uint8Array, divisor: Uint8Array): Uint8Array {
    const result = new Uint8Array(divisor.length)
    for (const b of data) {
        const factor = b ^ result[0]
        result.copyWithin(0, 1)
        result[result.length - 1] = 0
        for (let i = 0; i < divisor.length; i++) {
            result[i] ^= reedSolomonMultiply(divisor[i], factor)
        }
    }
    return result
}

function appendBits(val: number, len: number, bb: number[]): void {
    for (let i = len - 1; i >= 0; i--) {
        bb.push((val >>> i) & 1)
    }
}

export function encodeQrMatrix(text: string): QrMatrix {
    const bytes = new TextEncoder().encode(text)
    let version = 0
    for (let v = 1; v <= 40; v++) {
        const charCountBits = v <= 9 ? 8 : 16
        const dataBits = 4 + charCountBits + bytes.length * 8
        if (dataBits <= getNumDataCodewords(v) * 8) {
            version = v
            break
        }
    }
    if (version === 0) {
        throw new Error('Content exceeds QR Code maximum capacity')
    }

    // Build data bit buffer (Byte mode = 0100)
    const bb: number[] = []
    appendBits(0b0100, 4, bb)
    appendBits(bytes.length, version <= 9 ? 8 : 16, bb)
    for (const b of bytes) appendBits(b, 8, bb)

    const dataCapacityBits = getNumDataCodewords(version) * 8
    appendBits(0, Math.min(4, dataCapacityBits - bb.length), bb)
    appendBits(0, (8 - (bb.length % 8)) % 8, bb)
    for (let padByte = 0xec; bb.length < dataCapacityBits; padByte ^= 0xec ^ 0x11) {
        appendBits(padByte, 8, bb)
    }

    const dataCodewords = new Uint8Array(bb.length / 8)
    for (let i = 0; i < bb.length; i++) {
        dataCodewords[i >>> 3] |= bb[i] << (7 - (i & 7))
    }

    // Split into blocks & append Reed-Solomon ECC
    const numBlocks = NUM_ERROR_CORRECTION_BLOCKS_L[version]
    const blockEccLen = ECC_CODEWORDS_PER_BLOCK_L[version]
    const rawCodewords = Math.floor(getNumRawDataModules(version) / 8)
    const numShortBlocks = numBlocks - (rawCodewords % numBlocks)
    const shortBlockLen = Math.floor(rawCodewords / numBlocks)
    const rsDiv = reedSolomonComputeDivisor(blockEccLen)

    const blocks: Uint8Array[] = []
    let k = 0
    for (let i = 0; i < numBlocks; i++) {
        const datLen = shortBlockLen - blockEccLen + (i < numShortBlocks ? 0 : 1)
        const dat = dataCodewords.subarray(k, k + datLen)
        k += datLen
        const ecc = reedSolomonComputeRemainder(dat, rsDiv)
        const full = new Uint8Array(datLen + blockEccLen)
        full.set(dat, 0)
        full.set(ecc, datLen)
        blocks.push(full)
    }

    // Interleave data codewords, then ECC codewords
    const allCodewords: number[] = []
    const maxDataLen = shortBlockLen - blockEccLen + (numShortBlocks < numBlocks ? 1 : 0)
    for (let i = 0; i < maxDataLen; i++) {
        for (let j = 0; j < numBlocks; j++) {
            const datLen = blocks[j].length - blockEccLen
            if (i < datLen) allCodewords.push(blocks[j][i])
        }
    }
    for (let i = 0; i < blockEccLen; i++) {
        for (let j = 0; j < numBlocks; j++) {
            const datLen = blocks[j].length - blockEccLen
            allCodewords.push(blocks[j][datLen + i])
        }
    }

    // Initialize matrix & function mask
    const size = version * 4 + 17
    const modules: boolean[][] = Array.from({ length: size }, () => Array<boolean>(size).fill(false))
    const isFunction: boolean[][] = Array.from({ length: size }, () => Array<boolean>(size).fill(false))

    const setFunctionModule = (x: number, y: number, isDark: boolean) => {
        modules[y][x] = isDark
        isFunction[y][x] = true
    }

    // Timing patterns
    for (let i = 0; i < size; i++) {
        setFunctionModule(6, i, i % 2 === 0)
        setFunctionModule(i, 6, i % 2 === 0)
    }

    // Finder patterns & separators
    const drawFinder = (cx: number, cy: number) => {
        for (let dy = -4; dy <= 4; dy++) {
            for (let dx = -4; dx <= 4; dx++) {
                const xx = cx + dx
                const yy = cy + dy
                if (xx >= 0 && xx < size && yy >= 0 && yy < size) {
                    const dist = Math.max(Math.abs(dx), Math.abs(dy))
                    setFunctionModule(xx, yy, dist !== 2 && dist !== 4)
                }
            }
        }
    }
    drawFinder(3, 3)
    drawFinder(size - 4, 3)
    drawFinder(3, size - 4)

    // Alignment patterns
    const alignPos = getAlignmentPatternPositions(version)
    for (let i = 0; i < alignPos.length; i++) {
        for (let j = 0; j < alignPos.length; j++) {
            if (
                (i === 0 && j === 0) ||
                (i === 0 && j === alignPos.length - 1) ||
                (i === alignPos.length - 1 && j === 0)
            ) {
                continue
            }
            const cx = alignPos[i]
            const cy = alignPos[j]
            for (let dy = -2; dy <= 2; dy++) {
                for (let dx = -2; dx <= 2; dx++) {
                    setFunctionModule(cx + dx, cy + dy, Math.max(Math.abs(dx), Math.abs(dy)) !== 1)
                }
            }
        }
    }

    // Reserve format bits (populated after mask selection) & version bits
    const drawFormatBits = (mask: number) => {
        // EC Level L format indicator = 01
        const data = (0b01 << 3) | mask
        let rem = data
        for (let i = 0; i < 10; i++) rem = (rem << 1) ^ ((rem >>> 9) * 0x537)
        const bits = ((data << 10) | rem) ^ 0x5412
        for (let i = 0; i <= 5; i++) setFunctionModule(8, i, ((bits >>> i) & 1) !== 0)
        setFunctionModule(8, 7, ((bits >>> 6) & 1) !== 0)
        setFunctionModule(8, 8, ((bits >>> 7) & 1) !== 0)
        setFunctionModule(7, 8, ((bits >>> 8) & 1) !== 0)
        for (let i = 9; i < 15; i++) setFunctionModule(14 - i, 8, ((bits >>> i) & 1) !== 0)
        for (let i = 0; i < 8; i++) setFunctionModule(size - 1 - i, 8, ((bits >>> i) & 1) !== 0)
        for (let i = 8; i < 15; i++) setFunctionModule(8, size - 15 + i, ((bits >>> i) & 1) !== 0)
        setFunctionModule(8, size - 8, true) // Dark module
    }
    drawFormatBits(0)

    if (version >= 7) {
        let rem = version
        for (let i = 0; i < 12; i++) rem = (rem << 1) ^ ((rem >>> 11) * 0x1f25)
        const bits = (version << 12) | rem
        for (let i = 0; i < 18; i++) {
            const bit = ((bits >>> i) & 1) !== 0
            const a = size - 11 + (i % 3)
            const b = Math.floor(i / 3)
            setFunctionModule(a, b, bit)
            setFunctionModule(b, a, bit)
        }
    }

    // Place data + ECC codewords in zigzag columns
    let bitIdx = 0
    for (let right = size - 1; right >= 1; right -= 2) {
        if (right === 6) right = 5
        for (let vert = 0; vert < size; vert++) {
            for (let j = 0; j < 2; j++) {
                const x = right - j
                const upward = ((right + 1) & 2) === 0
                const y = upward ? size - 1 - vert : vert
                if (!isFunction[y][x] && bitIdx < allCodewords.length * 8) {
                    modules[y][x] = ((allCodewords[bitIdx >>> 3] >>> (7 - (bitIdx & 7))) & 1) !== 0
                    bitIdx++
                }
            }
        }
    }

    const applyMask = (mask: number) => {
        for (let y = 0; y < size; y++) {
            for (let x = 0; x < size; x++) {
                if (isFunction[y][x]) continue
                let invert = false
                switch (mask) {
                    case 0: invert = (x + y) % 2 === 0; break
                    case 1: invert = y % 2 === 0; break
                    case 2: invert = x % 3 === 0; break
                    case 3: invert = (x + y) % 3 === 0; break
                    case 4: invert = (Math.floor(x / 3) + Math.floor(y / 2)) % 2 === 0; break
                    case 5: invert = ((x * y) % 2) + ((x * y) % 3) === 0; break
                    case 6: invert = (((x * y) % 2) + ((x * y) % 3)) % 2 === 0; break
                    case 7: invert = (((x + y) % 2) + ((x * y) % 3)) % 2 === 0; break
                }
                if (invert) modules[y][x] = !modules[y][x]
            }
        }
    }

    const penaltyScore = (): number => {
        let score = 0
        // Rule 1: 5+ consecutive modules in row/col
        for (let y = 0; y < size; y++) {
            let runColor = modules[y][0]
            let runLen = 1
            for (let x = 1; x < size; x++) {
                if (modules[y][x] === runColor) {
                    runLen++
                    if (runLen === 5) score += 3
                    else if (runLen > 5) score += 1
                } else {
                    runColor = modules[y][x]
                    runLen = 1
                }
            }
        }
        for (let x = 0; x < size; x++) {
            let runColor = modules[0][x]
            let runLen = 1
            for (let y = 1; y < size; y++) {
                if (modules[y][x] === runColor) {
                    runLen++
                    if (runLen === 5) score += 3
                    else if (runLen > 5) score += 1
                } else {
                    runColor = modules[y][x]
                    runLen = 1
                }
            }
        }
        // Rule 2: 2x2 blocks of same color
        for (let y = 0; y < size - 1; y++) {
            for (let x = 0; x < size - 1; x++) {
                const c = modules[y][x]
                if (c === modules[y][x + 1] && c === modules[y + 1][x] && c === modules[y + 1][x + 1]) {
                    score += 3
                }
            }
        }
        // Rule 4: dark/light balance
        let dark = 0
        for (let y = 0; y < size; y++) {
            for (let x = 0; x < size; x++) if (modules[y][x]) dark++
        }
        const k = Math.ceil(Math.abs(dark * 20 - size * size * 10) / (size * size)) - 1
        score += Math.max(0, k) * 10
        return score
    }

    let bestMask = 0
    let bestPenalty = Number.POSITIVE_INFINITY
    for (let m = 0; m < 8; m++) {
        applyMask(m)
        drawFormatBits(m)
        const p = penaltyScore()
        if (p < bestPenalty) {
            bestPenalty = p
            bestMask = m
        }
        applyMask(m) // Undo XOR mask
    }
    applyMask(bestMask)
    drawFormatBits(bestMask)

    return { version, size, modules }
}

export function encodeQrSvgPath(matrix: QrMatrix, quietZone = 4): { viewBox: number; path: string } {
    const viewBox = matrix.size + quietZone * 2
    const parts: string[] = []
    for (let y = 0; y < matrix.size; y++) {
        for (let x = 0; x < matrix.size; x++) {
            if (matrix.modules[y][x]) {
                parts.push(`M${x + quietZone},${y + quietZone}h1v1h-1z`)
            }
        }
    }
    return { viewBox, path: parts.join('') }
}
