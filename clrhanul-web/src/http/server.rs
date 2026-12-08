trait IPAddressConvertable {
    fn simplify(self) -> SimplifiedAddress;
}

type SimplifiedAddress = (String, u16);
struct IPv4 {
    host: [u8; 4],
    port: u16,
}
struct IPv6 {
    host: [; 6],
}
impl IPAddressConvertable for IPv4 {
    fn simplify(self) -> SimplifiedAddress {
        (
            format!("{}.{}.{}.{}", self.host[0], self.host[1], self.host[2], self.host[3]),
            self.port
        )
    }
}

struct IPAddress<A>
where 
    A: IPAddressConvertable
{
    addr: A,
}

fn test() {
    let a = IPAddress {
        addr: IPv4 {
            host: [0, 0, 0, 0],
            port: 8000
        },
    };
}