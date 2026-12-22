# hio

Runtime assíncrono multiplataforma, com thread única por núcleo e baixo consumo de memória, projetado especificamente para mecanismos de armazenamento e transporte de rede por múltiplos caminhos.

Cada núcleo de execução mantém seu próprio laço de eventos e pool de memória privados, elimina operações atômicas e contenção de bloqueios no caminho crítico e devolve automaticamente ao sistema operacional a memória física ociosa depois que os picos de alta concorrência se dissipam.

## Avaliação de desempenho

Compilação nativa em 11 máquinas físicas, com comparação na mesma máquina contra `tokio`, `smol`, `compio`, `monoio` e diversas bibliotecas de canais, filas e buffers de bytes, abrangendo Linux (x86_64, aarch64), macOS e Windows, em um total de 103 cenários comparáveis. A média geométrica da aceleração em todos os cenários é de ×1,4 (valores acima de 1 indicam que o hio é mais rápido):

| Plataforma | Nº de hosts | Speedup médio geométrico |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

As primitivas de sincronização (×6,6), a resolução de nomes de domínio (×4,4), os temporizadores (×3,8), os sinais (×3) e a derivação de tarefas (×2,6) estão à frente; canais, rede e clientes de requisição já igualaram a referência (×1), restando apenas a tabela de slots (×0,7) em desvantagem. Os itens de melhoria estão registrados em [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). O resumo por categoria, a comparação cenário a cenário e os detalhes por componente estão em [relatório de avaliação](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Recursos principais

- Agendamento uniconcore: cabeçalho de tarefa com contador deslocado de 56 bytes, anel de prontos fixo de 2 KB acoplado a uma lista encadeada de transbordo invasiva, roda de tempo hierárquica com bitmap de 4 KB; memória residente por núcleo inferior a 64 KB e zero instruções atômicas no caminho crítico.
- Recuperação elástica de páginas físicas: uma tabela de slots de bitmap de duas camadas para micropáginas de 4 KB, combinada com o `PagedGenSlab` sem discriminadores e um limite inferior monótono por geração para evitar acertos falsos, permite que um pool de buffers com cinco níveis de alinhamento de página devolva automaticamente a memória física conforme o nível deslizante. Em conjunto com o módulo `idle` do `hio_tcp`, cada uma das 20.000 conexões TCP ociosas no Linux ocupa apenas 15 bytes no heap (311,2 KiB de memória total do heap; veja [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) e [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem) para detalhes).
- Driver nativo multiplataforma: no Linux, kernels modernos (5.1+) usam `io_uring` por padrão e mantêm o offload no kernel, com fallback automático para `epoll` em kernels antigos ou contêineres restritos; o backend pode ser especificado com `RuntimeBuilder::backend` / `Backend` ou `HIO_LINUX_BACKEND`, e o backend efetivo pode ser consultado com `Runtime::backend()`; o macOS adapta as classes de serviço aos núcleos de desempenho e eficiência e às dicas de bytes de eventos; o Windows integra sondagem de atividade com zero bytes e um anel de E/S sem threads. Cada plataforma é separada em pacotes independentes, com compilação isolada.
- Ajuste adaptativo à plataforma: durante a compilação, detecta o modo de baixo consumo, a cota de CPU do cgroup e os nós NUMA locais, passa automaticamente a usar espera por interrupções, evita threads de polling no kernel e aloca filas circulares no nó local; as threads bloqueantes têm sua prioridade reduzida conforme a plataforma (classe de serviço em segundo plano no macOS, EcoQoS no Windows e, no Linux, restrição ao conjunto de núcleos de eficiência energética), podendo essas configurações ser substituídas por `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA` e `HIO_NO_NUMA_LOCAL`.
- Fatiamento ortogonal de capacidades: a base de rede, a transmissão em fluxo, os datagramas, os sockets de domínio local, a leitura e escrita de arquivos, a resolução de nomes de domínio, a transmissão criptografada, a compressão de conteúdo e as requisições de hipertexto são desacoplados entre si. Os recursos são ativados conforme a necessidade, e os módulos não habilitados não geram custo de compilação.
- Empréstimo puro de propriedade: toda a pilha se baseia em um modelo de cópia zero com empréstimo de propriedade e janelas gerenciadas; os fluxos criptografados adotam criptografia e descriptografia in loco, sem buffer duplo, e oferecem suporte a offload no kernel; o mecanismo de requisições usa chaves de site embutidas e varredura vetorial com largura de palavra.

## Estrutura de pacotes em camadas

O workspace é organizado em camadas por direção de dependência: contratos, base, fundamentos POSIX, backends, agendamento, domínio e protocolos, aplicações e fachada, além de um suite de avaliação entre runtimes. Cada camada depende apenas da camada inferior, e os membros podem ser publicados de forma independente.

1. Camada de contratos: `hio_trait` (protocolo de decomposição de buffers, topologia de hardware, ativação entre núcleos e traits ortogonais de drivers).
2. Camada de infraestrutura: `hio_slab` (listas encadeadas intrusivas e tabelas de slots de micropáginas), `hio_buf` (decomposição por ponteiros brutos, buffers fatiados não atômicos, pools de memória de cinco níveis e combinadores genéricos de fluxos), `hio_queue` (anel de memória compartilhada sem locks entre processos, tabela de slots com seqlock e sincronização por espera em endereço).
3. Camada de base POSIX: `hio_posix` (abstração POSIX compartilhada pelos backends de Linux e macOS), `hio_linux_sys` (primitivas de sistema compartilhadas pelos dois loops de eventos do Linux), `hio_fsblock` (motor de arquivos bloqueante, que gera o encaminhamento do driver de arquivos com `fs_driver_impl!`), `hio_reactor` (motor de prontidão compartilhado pelos dois loops de eventos POSIX, que gera o encaminhamento dos drivers de soquetes com `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` e `uds_driver_impl!`).
4. Camada de backends: `hio_uring` (acesso direto ao anel `io_uring`, sem wrappers, com waiters multi-shot compartilhando a máquina de estados `multishot`), `hio_linux` (adaptação automática entre `io_uring` e `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, o backend `hio_mock` de testes de caos determinísticos exclusivamente em memória e o backend bare-metal `hio_bare`. Os drivers de soquetes e arquivos de `hio_epoll` e `hio_mac` são gerados por macros da camada de base, restando apenas os loops de eventos, os handles públicos e as chamadas de sistema da plataforma.
5. Camada de escalonamento: `hio_exec` (loop de eventos de núcleo único e pool de bloqueio com inicialização preguiçosa), `hio_sync` (primitivas de sincronização inline na pilha e sem alocações no heap), `hio_mesh` (malha de canais entre núcleos com alocação preguiçosa sob demanda), `hio_chan` (canais bloqueantes e assíncronos sem locks).
6. Camadas de domínio e protocolo: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` e `hio_req`, além dos compartilhados entre cliente e servidor: `hio_http_base` (gramática de campos, Huffman e inteiros com prefixo comuns a HTTP/1.1, HTTP/2 e HTTP/3), `hio_compress` (negociação de `Accept-Encoding` conforme RFC 9110, contrato de codificação/decodificação sem `dyn` e implementações para Zstandard/Brotli/gzip), `hio_h2` (HPACK, codificação/decodificação de quadros conforme RFC 9113 e porta de difusão por geração em um único núcleo) e `hio_http1` (varredura de bytes de controle com SIMD, tabela de tokens conforme RFC 9110, divisão de linhas de campo, janela de pré-leitura e decodificação de chunked).
7. Camada de aplicação: `hio_srv` (servidor para HTTP/1.1, HTTP/2 e HTTP/3), `hio_srv_mw` (middleware HTTP genérico: IP de cliente confiável, CORS, limite de tamanho do corpo da requisição e tempo de processamento), `hio_restart` (transição sem interrupção na escuta e redirecionamento via eBPF), `hio_quic` (transporte QUIC), `hio_quic_dcid` (layout do ID de conexão de destino QUIC, compartilhado entre a pilha em modo de usuário e o roteamento de reinicialização via eBPF), `hio_h3` (HTTP/3 e QPACK), `hio_cert` (cache dinâmico de certificados em um único núcleo) e `hio_cert_trait` (contrato de carregamento de certificados).

8. Camada de fachada: `hio_macro` (macros processuais de dependência zero com a biblioteca padrão) e a fachada de montagem estática de nível superior `hio` (nome do pacote e nome da biblioteca ambos `hio`, com símbolos internos de ajuste e conexão encapsulados via `#[doc(hidden)]`).
9. Suíte de avaliação: `hio_bench` (benchmarks de desempenho entre runtimes) e `hio_bench_mem` (prova de memória de conexões ociosas em processo isolado).

O núcleo RPC, o extrator de cookies de dispositivo e de códigos de verificação, e o gerador de código sem macros foram separados para o repositório independente [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`). O tempo de execução do navegador está em `@i18n.site/icode`. Ao compilar ambos os repositórios a partir do código-fonte, é necessário fazer o checkout de `hix` no diretório de mesmo nível deste repositório (`../hix`); ao consumir apenas o crate já publicado, basta depender deste tempo de execução por versão, sem necessidade de fazer o checkout do código-fonte.

## Uso e interfaces

Para a divisão de tarefas e a evolução da arquitetura, consulte [issue](https://atomgit.com/anydb/hio/tree/main/issue). O nome do pacote de fachada é `hio`, e o nome da biblioteca é `hio`.

A interface pública habilita por padrão `macro`, `epoll` e `uring`; o exemplo de núcleo único abaixo requer a habilitação da feature `req` (que inclui implicitamente `tcp`, `dns`, `tls`, `fs` e a compressão completa com `zstd`/`br`/`gzip`), enquanto o exemplo de múltiplos núcleos requer a habilitação de `tcp`.

Ao habilitar `srv` ou `req`, a interface pública encadeia por padrão os três algoritmos de compressão. Para manter apenas um algoritmo, use as fatias `compress-zstd`, `compress-br` ou `compress-gzip`. Se for necessária apenas a negociação e o contrato (sem vincular nenhum codificador/decodificador), use `compress`.

A interface pública também expõe a tabela de slots genérica `hio::slab`, a gramática e a codificação/decodificação de formato de linha `hio::http`, o contrato de codificação de conteúdo `hio::compress` (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` e as configurações de cada algoritmo) e o backend de teste determinístico `hio::mock`. As implementações e os testes de protocolo podem ser reutilizados diretamente, sem necessidade de conexão direta com os pacotes de nível inferior.

Exemplo minimalista de execução em núcleo único:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Cria o cliente e dispara uma requisição HTTPS, lendo o corpo completo da resposta
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Interfaces de conveniência

A fachada `hio::tcp` adiciona funções convenientes baseadas no núcleo atual, dispensando a criação manual de `NetCore`:

```rust
#[hio::main]
async fn main() -> std::io::Result<()> {
    let listener = hio::tcp::listen("127.0.0.1:8080")?;
    let stream = hio::tcp::connect_host("example.com", 443).await?;
    // ...
    drop((listener, stream));
    Ok(())
}
```

- `listen` / `listen_reused`: vincula endereços de escuta ao núcleo de runtime atual; o segundo habilita a reutilização de endereço.
- `connect`: conecta a um endereço numérico.
- `connect_host` (requer a funcionalidade `dns`): literais de IP conectam diretamente; domínios são resolvidos de forma intercalada A/AAAA com corrida escalonada por endereço — famílias com defeito ou endereços mortos custam apenas uma fração de um RTT.
- `hio::current_resolver` / `hio::try_current_resolver`: obtém o resolvedor na thread do núcleo atual.

Interfaces de conveniência no lado de buffers e arquivos:

- `hio::buf::ReadRentExt::append(buf)`: lê diretamente na capacidade remanescente do `Vec` e estende o comprimento; se a capacidade livre for zero, retorna `Ok(0)` sem alocar intermediários.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: a escrita posicionada passa a usar um receptor compartilhado; o backend envia com deslocamento explícito, permitindo que escritas em intervalos não sobrepostos avancem simultaneamente.

Exemplo de escuta simétrica multinúcleo (sem overhead de filas entre núcleos):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Associa e reutiliza o endereço de escuta
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Recebe em janelas gerenciadas e reescreve inalterado (`write` faz zero-copy adaptativo conforme o tamanho da carga útil)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
