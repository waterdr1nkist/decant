// The style pack that's in use, once it has been read and checked. Apart, so that settings, sounds, jars and icons can all ask without asking each other.
import type { Pack } from './pack'

export const worn = $state<{ pack: Pack | null }>({ pack: null })
