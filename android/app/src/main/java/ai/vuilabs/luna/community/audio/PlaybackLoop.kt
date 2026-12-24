package ai.vuilabs.luna.community.audio

/**
 * Hands queued chunks to [play] in order while [active]. Once [draining], it returns as soon
 * as the queue is empty; otherwise it keeps waiting for more audio.
 */
fun <T : Any> playQueued(
    queue: BoundedChunkQueue<T>,
    active: () -> Boolean,
    draining: () -> Boolean,
    pollMs: Long = 150,
    play: (T) -> Unit,
) {
    while (active()) {
        val chunk = queue.poll(pollMs)
        if (chunk == null) {
            // Check the size again: a chunk may have arrived just before draining was set.
            if (draining() && queue.size == 0) return
            continue
        }
        if (!active()) return
        play(chunk)
    }
}
