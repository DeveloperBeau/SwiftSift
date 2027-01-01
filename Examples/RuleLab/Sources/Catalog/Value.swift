/// A value used in the pinned settings and diagnostic records.
package enum Value: Codable, Equatable, Sendable {
    case text(String)
    case integer(Int)
    case group([String: Value])
    case list([String])
    case null

    package init(from decoder: any Decoder) throws {
        let value = try decoder.singleValueContainer()
        if value.decodeNil() { self = .null }
        else if let text = try? value.decode(String.self) { self = .text(text) }
        else if let number = try? value.decode(Int.self) { self = .integer(number) }
        else if let list = try? value.decode([String].self) { self = .list(list) }
        else { self = .group(try value.decode([String: Value].self)) }
    }

    package func encode(to encoder: any Encoder) throws {
        var value = encoder.singleValueContainer()
        switch self {
        case .text(let text): try value.encode(text)
        case .integer(let number): try value.encode(number)
        case .group(let fields): try value.encode(fields)
        case .list(let list): try value.encode(list)
        case .null: try value.encodeNil()
        }
    }
}
