//! A small built-in table of well-known and popular developer ports.
//!
//! The names are *hints*: a port number only says what a service usually is,
//! never what is really listening. The owning process shown by `portscope`
//! is always the ground truth.

/// One entry of the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Service {
    /// Port number.
    pub port: u16,
    /// Short service name.
    pub name: &'static str,
    /// One-line description.
    pub description: &'static str,
}

const fn s(port: u16, name: &'static str, description: &'static str) -> Service {
    Service { port, name, description }
}

/// Sorted by port, unique. Enforced by a unit test.
pub static SERVICES: &[Service] = &[
    s(20, "ftp-data", "FTP data channel"),
    s(21, "ftp", "File Transfer Protocol control"),
    s(22, "ssh", "Secure Shell / SFTP"),
    s(23, "telnet", "Telnet (unencrypted remote shell)"),
    s(25, "smtp", "Mail transfer between servers"),
    s(53, "dns", "Domain Name System"),
    s(67, "dhcp-server", "DHCP server"),
    s(68, "dhcp-client", "DHCP client"),
    s(69, "tftp", "Trivial File Transfer Protocol"),
    s(80, "http", "Web server (plain HTTP)"),
    s(88, "kerberos", "Kerberos authentication"),
    s(110, "pop3", "Mailbox access (POP3)"),
    s(111, "rpcbind", "ONC RPC port mapper"),
    s(123, "ntp", "Network Time Protocol"),
    s(135, "msrpc", "Microsoft RPC endpoint mapper"),
    s(137, "netbios-ns", "NetBIOS name service"),
    s(138, "netbios-dgm", "NetBIOS datagram service"),
    s(139, "netbios-ssn", "NetBIOS session service"),
    s(143, "imap", "Mailbox access (IMAP)"),
    s(161, "snmp", "Simple Network Management Protocol"),
    s(389, "ldap", "Directory service (LDAP)"),
    s(443, "https", "Web server (TLS)"),
    s(445, "smb", "Windows file sharing (SMB/CIFS)"),
    s(465, "smtps", "Mail submission over implicit TLS"),
    s(500, "isakmp", "IPsec key exchange (IKE)"),
    s(514, "syslog", "Syslog"),
    s(515, "lpd", "Line printer daemon"),
    s(587, "submission", "Mail submission (STARTTLS)"),
    s(631, "ipp", "Internet Printing Protocol (CUPS)"),
    s(636, "ldaps", "LDAP over TLS"),
    s(873, "rsync", "rsync daemon"),
    s(993, "imaps", "IMAP over TLS"),
    s(995, "pop3s", "POP3 over TLS"),
    s(1080, "socks", "SOCKS proxy"),
    s(1194, "openvpn", "OpenVPN"),
    s(1433, "mssql", "Microsoft SQL Server"),
    s(1434, "mssql-browser", "SQL Server Browser (UDP)"),
    s(1521, "oracle", "Oracle database listener"),
    s(1701, "l2tp", "Layer 2 Tunneling Protocol"),
    s(1723, "pptp", "PPTP VPN"),
    s(1883, "mqtt", "MQTT broker"),
    s(1900, "ssdp", "UPnP discovery (SSDP)"),
    s(2049, "nfs", "Network File System"),
    s(2181, "zookeeper", "Apache ZooKeeper"),
    s(2375, "docker", "Docker daemon (unencrypted API)"),
    s(2376, "docker-tls", "Docker daemon (TLS API)"),
    s(2379, "etcd-client", "etcd client API"),
    s(2380, "etcd-peer", "etcd peer traffic"),
    s(3000, "dev-server", "Node/Rails/Grafana style dev server"),
    s(3306, "mysql", "MySQL / MariaDB"),
    s(3389, "rdp", "Windows Remote Desktop"),
    s(3478, "stun", "STUN/TURN (WebRTC)"),
    s(4000, "dev-server", "Common development server port"),
    s(4222, "nats", "NATS messaging"),
    s(4369, "epmd", "Erlang port mapper (RabbitMQ)"),
    s(4500, "ipsec-nat-t", "IPsec NAT traversal"),
    s(5000, "dev-server", "Flask / Docker registry / UPnP"),
    s(5060, "sip", "Session Initiation Protocol"),
    s(5173, "vite", "Vite dev server"),
    s(5353, "mdns", "Multicast DNS / Bonjour"),
    s(5355, "llmnr", "Link-Local Multicast Name Resolution"),
    s(5432, "postgresql", "PostgreSQL"),
    s(5601, "kibana", "Kibana"),
    s(5672, "amqp", "RabbitMQ / AMQP"),
    s(5900, "vnc", "VNC remote desktop"),
    s(5984, "couchdb", "Apache CouchDB"),
    s(5985, "winrm", "Windows Remote Management (HTTP)"),
    s(5986, "winrm-tls", "Windows Remote Management (HTTPS)"),
    s(6379, "redis", "Redis"),
    s(6443, "kubernetes-api", "Kubernetes API server"),
    s(6881, "bittorrent", "BitTorrent"),
    s(7001, "weblogic", "Oracle WebLogic"),
    s(8000, "http-alt", "Python http.server / Django dev"),
    s(8008, "http-alt", "Alternate HTTP"),
    s(8080, "http-proxy", "Alternate HTTP / proxies / dev servers"),
    s(8081, "http-alt", "Alternate HTTP"),
    s(8086, "influxdb", "InfluxDB"),
    s(8123, "home-assistant", "Home Assistant"),
    s(8443, "https-alt", "Alternate HTTPS"),
    s(8500, "consul", "HashiCorp Consul"),
    s(8883, "mqtts", "MQTT over TLS"),
    s(8888, "jupyter", "Jupyter / alternate HTTP"),
    s(9000, "dev-server", "PHP-FPM / SonarQube / MinIO"),
    s(9090, "prometheus", "Prometheus / Cockpit"),
    s(9092, "kafka", "Apache Kafka broker"),
    s(9100, "jetdirect", "Raw printing / node exporter"),
    s(9200, "elasticsearch", "Elasticsearch HTTP"),
    s(9300, "elasticsearch-node", "Elasticsearch transport"),
    s(9418, "git", "git:// protocol"),
    s(10250, "kubelet", "Kubernetes kubelet API"),
    s(11211, "memcached", "Memcached"),
    s(11434, "ollama", "Ollama local LLM server"),
    s(15672, "rabbitmq-mgmt", "RabbitMQ management UI"),
    s(25565, "minecraft", "Minecraft server"),
    s(27017, "mongodb", "MongoDB"),
    s(32400, "plex", "Plex Media Server"),
    s(51820, "wireguard", "WireGuard VPN"),
];

/// Look up the usual service for a port.
pub fn lookup(port: u16) -> Option<&'static Service> {
    SERVICES.binary_search_by_key(&port, |svc| svc.port).ok().map(|i| &SERVICES[i])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_sorted_and_unique() {
        for pair in SERVICES.windows(2) {
            assert!(pair[0].port < pair[1].port, "{} must come before {}", pair[0].port, pair[1].port);
        }
    }

    #[test]
    fn lookup_works() {
        assert_eq!(lookup(443).unwrap().name, "https");
        assert_eq!(lookup(5432).unwrap().name, "postgresql");
        assert!(lookup(23054).is_none());
    }
}
