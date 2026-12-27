import Foundation

/// The cards of the opened island (#157). The list follows the newest row until the reader scrolls up. From then
/// on no card moves under their eyes, until they are back at the end or ask for it (回到实时).
public struct IslandCards: Equatable, Sendable {
    /// How far from the end (pt) still counts as the end, as in the Web transcript.
    public static let tail: Double = 24
    /// Cards that the snapshot drops stay while the reader is further up. More than this many lay out too slowly (#4).
    public static let maxRows = 4 * CaptionSnapshot.maxRows

    public private(set) var rows: [CaptionRow] = []
    public var following = true
    private var sessionId = ""

    public init() {}

    public mutating func update(_ snapshot: CaptionSnapshot) {
        if snapshot.rows.isEmpty || snapshot.sessionId != sessionId { following = true }
        sessionId = snapshot.sessionId
        var dropped: [CaptionRow] = []
        if !following {
            // Only cards from the front: a row that is gone from the middle or the end was withdrawn.
            let ids = Set(snapshot.rows.map(\.id))
            dropped = Array(rows.prefix { !ids.contains($0.id) })
        }
        rows = Array((dropped + snapshot.rows).suffix(Self.maxRows))
    }

    /// Whether the list follows the newest row after its offset from the start changed from `old` to `new`. New text
    /// makes the content longer and leaves the offset, so only a smaller offset is the reader's.
    public func follows(from old: Double, to new: Double, content: Double, viewport: Double) -> Bool {
        if content - viewport - new <= Self.tail { return true }
        return following && new >= old - 1
    }
}
