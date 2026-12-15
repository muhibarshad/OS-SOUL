import '@testing-library/jest-dom'
import { TextDecoder, TextEncoder } from 'util'

// jsdom does not ship these; connection.ts decodes base64url JSON with TextDecoder.
if (typeof global.TextDecoder === 'undefined') global.TextDecoder = TextDecoder
if (typeof global.TextEncoder === 'undefined') global.TextEncoder = TextEncoder
