const std = @import("std");

const Aes128 = std.crypto.core.aes.Aes128;
const Allocator = std.mem.Allocator;

const block_len = 16;
const Key = [block_len]u8;
const Tag = [block_len]u8;

const target = "from=alice&to=mallory&amount=1000000&note=rent!!";
const runs = 100;
const fixed_blocks = 3;

fn validLen(len: usize) bool {
    return len != 0 and len % block_len == 0;
}

fn mac(key: Key, msg: []const u8) error{InvalidLength}!Tag {
    if (!validLen(msg.len)) {
        return error.InvalidLength;
    }

    const cipher = Aes128.initEnc(key);
    var x: [block_len]u8 = @splat(0);

    var off: usize = 0;
    while (off < msg.len) : (off += block_len) {
        var blk: [block_len]u8 = undefined;
        for (&blk, x, msg[off..][0..block_len]) |*b, xi, mi| {
            b.* = xi ^ mi;
        }
        cipher.encrypt(&x, &blk);
    }

    return x;
}

fn verify(key: Key, msg: []const u8, tag: []const u8) bool {
    if (!validLen(msg.len) or tag.len != block_len) {
        return false;
    }

    const expected = mac(key, msg) catch return false;
    return std.crypto.timing_safe.eql(Tag, expected, tag[0..block_len].*);
}

const QueryError = error{ InvalidLength, OutOfMemory };
const Entry = struct { msg: []u8, tag: Tag };

const Oracle = struct {
    alloc: Allocator,
    key: Key,
    fixed_blocks: ?usize,
    log: std.ArrayList(Entry) = .empty,

    fn init(alloc: Allocator, fixed: ?usize) Oracle {
        var key: Key = undefined;
        std.posix.getrandom(&key) catch @panic("OS random failed");
        return .{ .alloc = alloc, .key = key, .fixed_blocks = fixed };
    }

    fn deinit(self: *Oracle) void {
        for (self.log.items) |e| {
            self.alloc.free(e.msg);
        }
        self.log.deinit(self.alloc);
    }

    fn accepts(self: Oracle, len: usize) bool {
        const want = self.fixed_blocks orelse return validLen(len);
        return len == want * block_len;
    }

    fn query(self: *Oracle, msg: []const u8) QueryError!Tag {
        if (!self.accepts(msg.len)) {
            return error.InvalidLength;
        }

        const tag = try mac(self.key, msg);
        const copy = try self.alloc.dupe(u8, msg);
        errdefer self.alloc.free(copy);

        try self.log.append(self.alloc, .{ .msg = copy, .tag = tag });
        return tag;
    }

    fn vrfy(self: Oracle, msg: []const u8, tag: []const u8) bool {
        return self.accepts(msg.len) and verify(self.key, msg, tag);
    }

    fn received(self: Oracle, msg: []const u8) bool {
        for (self.log.items) |e| {
            if (std.mem.eql(u8, e.msg, msg)) {
                return true;
            }
        }
        return false;
    }
};

fn forge(alloc: Allocator, oracle: anytype, msg: []const u8) QueryError!Tag {
    const t = try oracle.query(msg[0..block_len]);

    const second = try alloc.dupe(u8, msg[block_len..]);
    defer alloc.free(second);
    for (second[0..block_len], t) |*b, ti| {
        b.* ^= ti;
    }

    return oracle.query(second);
}

pub fn main() !void {
    const alloc = std.heap.page_allocator;

    var buf: [2048]u8 = undefined;
    var stdout = std.fs.File.stdout().writer(&buf);
    const out = &stdout.interface;
    defer out.flush() catch {};

    const args = try std.process.argsAlloc(alloc);
    if (args.len > 1 and std.mem.eql(u8, args[1], "fixed")) {
        return demoFixed(alloc, out);
    }
    return demo(alloc, out);
}

fn demo(alloc: Allocator, out: *std.Io.Writer) !void {
    var successes: usize = 0;

    for (0..runs) |run| {
        var oracle = Oracle.init(alloc, null);
        defer oracle.deinit();

        const forged = try forge(alloc, &oracle, target);
        const received = oracle.received(target);
        const accepted = oracle.vrfy(target, &forged);
        if (!received and accepted) {
            successes += 1;
        }

        if (run != 0) {
            continue;
        }
        for (oracle.log.items, 1..) |e, i| {
            try out.print("query {d}: {x}\ntag {d}: {x}\n", .{ i, e.msg, i, e.tag });
        }
        try out.print("forged tag: {x}\n", .{forged});
        try out.print("oracle received target: {}\n", .{received});
        try out.print("verify(target, forged): {}\n", .{accepted});
    }

    try out.print("successful forgeries: {d}/{d}\n", .{ successes, runs });
}

fn demoFixed(alloc: Allocator, out: *std.Io.Writer) !void {
    var oracle = Oracle.init(alloc, fixed_blocks);
    defer oracle.deinit();

    if (forge(alloc, &oracle, target)) |_| {
        try out.print("attack succeeded\n", .{});
    } else |err| {
        try out.print("attack failed at query {d}: {s}\n", .{ oracle.log.items.len + 1, @errorName(err) });
    }
}

const test_key_hex = "2b7e151628aed2a6abf7158809cf4f3c";
const test_msg_hex =
    "6bc1bee22e409f96e93d7e117393172a" ++
    "ae2d8a571e03ac9c9eb76fac45af8e51" ++
    "30c81c46a35ce411e5fbc1191a0a52ef" ++
    "f69f2445df4f9b17ad2b417be66c3710";

const KnownAnswer = struct { blocks: usize, tag_hex: []const u8 };
const known_answers = [_]KnownAnswer{
    .{ .blocks = 1, .tag_hex = "3ad77bb40d7a3660a89ecaf32466ef97" },
    .{ .blocks = 2, .tag_hex = "b148c17f309ee692287ae57cf12add49" },
    .{ .blocks = 3, .tag_hex = "c93d11bfaf08c5dc4d90b37b4dee002b" },
    .{ .blocks = 4, .tag_hex = "a7356e1207bb406639e5e5ceb9a9ed93" },
};

fn hex(comptime n: usize, s: []const u8) [n]u8 {
    var out: [n]u8 = undefined;
    _ = std.fmt.hexToBytes(&out, s) catch unreachable;
    return out;
}

test "known-answer tags match and verify" {
    const key = hex(16, test_key_hex);
    const msg = hex(64, test_msg_hex);

    for (known_answers) |ka| {
        const part = msg[0 .. ka.blocks * block_len];
        const want = hex(16, ka.tag_hex);

        try std.testing.expectEqual(want, try mac(key, part));
        try std.testing.expect(verify(key, part, &want));
    }
}

test "invalid message lengths" {
    const key = hex(16, test_key_hex);
    const msg = hex(64, test_msg_hex);
    const tag = hex(16, known_answers[0].tag_hex);

    try std.testing.expectError(error.InvalidLength, mac(key, msg[0..0]));
    try std.testing.expectError(error.InvalidLength, mac(key, msg[0..17]));
    try std.testing.expect(!verify(key, msg[0..0], &tag));
    try std.testing.expect(!verify(key, msg[0..17], &tag));
}

test "invalid tag lengths" {
    const key = hex(16, test_key_hex);
    const msg = hex(64, test_msg_hex);
    const tag = hex(16, known_answers[0].tag_hex);
    const long = tag ++ [_]u8{0};

    try std.testing.expect(!verify(key, msg[0..16], tag[0..0]));
    try std.testing.expect(!verify(key, msg[0..16], tag[0..15]));
    try std.testing.expect(!verify(key, msg[0..16], &long));
}

test "single bit flips are rejected" {
    const key = hex(16, test_key_hex);
    const msg = hex(64, test_msg_hex);

    for (known_answers) |ka| {
        const part = msg[0 .. ka.blocks * block_len];
        const tag = hex(16, ka.tag_hex);

        var bad_msg: [64]u8 = msg;
        bad_msg[0] ^= 1;
        try std.testing.expect(!verify(key, bad_msg[0..part.len], &tag));

        var bad_tag = tag;
        bad_tag[0] ^= 1;
        try std.testing.expect(!verify(key, part, &bad_tag));
    }
}

test "forgery verifies on unqueried target" {
    const alloc = std.testing.allocator;

    for (2..9) |blocks| {
        var oracle = Oracle.init(alloc, null);
        defer oracle.deinit();
        const msg = try alloc.alloc(u8, blocks * block_len);
        defer alloc.free(msg);
        std.crypto.random.bytes(msg);

        const forged = try forge(alloc, &oracle, msg);

        try std.testing.expectEqual(@as(usize, 2), oracle.log.items.len);
        try std.testing.expect(!oracle.received(msg));
        try std.testing.expect(oracle.vrfy(msg, &forged));
    }
}

test "fixed-length oracle rejects the first query" {
    const alloc = std.testing.allocator;
    var oracle = Oracle.init(alloc, fixed_blocks);
    defer oracle.deinit();
    const msg: [fixed_blocks * block_len]u8 = @splat(0);

    try std.testing.expectError(error.InvalidLength, forge(alloc, &oracle, &msg));
    try std.testing.expectEqual(@as(usize, 0), oracle.log.items.len);
}
