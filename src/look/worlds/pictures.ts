/** What each style looks like by day and by night: photographs of Decant, for the places where one is chosen. */
const ALL = import.meta.glob<string>('./pictures/*.webp', { eager: true, query: '?url', import: 'default' })
export const picture = (pack: string, light: boolean): string | undefined => ALL[`./pictures/${pack}-${light ? 'light' : 'dark'}.webp`]
