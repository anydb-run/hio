# hio_bench

የhio ኮምፖነንት የተለያዩ ሩንታይም አካባቢዎችን የሚሸፍን የመሠረት ፈተና ስብስብ። `buf`፣ `slab`፣ `queue`፣ `spawn`（ኮሮች መካከል የግሪድ ማንቃትን እና የመዝገብ ማስተላለፊያን ጨምሮ）፣ `timer`፣ `sync`፣ `signal`፣ `chan`፣ `net`፣ `fs`፣ `req`፣ `tls`፣ `dns`፣ `mock` የሚባሉ ሁሉም የመሠረት ፈተና ቡድኖች በhio ተግባር ውስጥ ተገባጭፈዋል፣ ከተፎክሯችን ጋር በተመሳሳይ ማሽን ላይ ተነጻጽረዋል።

እያንዳንዱ ግሙጅ መሳሪያ በእውነተኛ ሃርድዌር ላይ በቀጥታ ይሠራል፣ ተራገፊ ሲሙሌተር አይጠቀምም፡ የግንኙነት አቅም ያላቸው ማሽኖች በቦታ ላይ ይገነባሉ እና ይገዙ፤ `build: false` የሆኑ የመሥራት-ብቻ መሳሪያዎች (ለምሳሌ `6t`) በ `build.js` የተመደበው የግንኙነት ማሽን ይገነባል፣ ውጤቱ ወደ ረግጫ መሳሪያ ተመላሽ ተደርጎ በቀጥታ ይገዛል። ውጤቶች በማሽን በ JSON ይመለሳሉ፣ ሲቀላቀሉ የተረጋገጠ ፍንጭ ይገምገማል፣ መጨረሻው ወደ ሰነድ ውስጥ ያለው የአስፈጻሚነት ተግባር ይቀላቀላል።

${ ./bench/overview.md }

## ፍጹምነት እና metadata

እያንዳንዱ የውጤት ጊዜ `meta` ይይዛል፡ የስሪት ቤብሊዮተክ ቫርዬን፣ የግንኙነት ባህሪያት፣ የራንታይም ገጽፈ ብዛት፣ ስር ያለው የኤቨንት ሪአክተር (`io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`)፣ የቀጥታ I/O ማለት ወይም አለመሆኑ፣ የSIMD ማለት ወይም አለመሆኑ፣ የፍሊጥ ምክንያት፣ እና `hio` ራንታይም በተፈጸመ ሁኔታ የሚሰራው የሃርድዌር ደረጃ ማጣቀሻ `meta.profile`።

Linux መሳሪያ ኒኤል `io_uring` አያግዛም ቢሆን (ለምሳሌ `6t` ላይ ያለው Linux 4.9)፣ ሁሉም `hio` ስኬኖ በራስ-ሙከራ `epoll` ምላሽ ይሰራሉ፤ `compio` እና `monoio` በዚህ መሳሪያ ላይ ይፈላሉ፣ የLinux ፍንጭ አይጎዳም። የፈሉት ጊዜዎች ዜሮ ሆነው አይቀራጩም፣ ጥቅል JSON ውስጥ `meta.skip_reason` ይኖራል፤ ዝርዝር ሰንጠረዥ በተፈጸመው ጊዜዎች ብቻ ያስቀምጣል፣ የፈሉት ጊዜዎች ከጠቀላቋ ተጠቃሽ አይሆኑም። በሥራ ጊዜ የተገኙ ችግሮችም አንድ ጊዜ ብቻ ይጠፋሉ፡ ጉዳዩ በጊዜ-ገጽፈ ውስጥ ግጭት (ለምሳሌ ኒኤል ሶኬት መጋጠሚያ) ሲያመጣ፣ ብዜንችማርክ ፈጣነት ይቀጥላል፣ ሁሉንም ጊዜ ስሪት-ፍሊጥ ይገልጻል እና ምክንያቱን ይጽፋል፣ ሌሎቹ ጊዜዎች መቀጠል ይቀጥላሉ፣ የብዙ-ማሽን ማግኘት በአንድ የአካባቢ ችግር ምክንያት አይጠፋም።

ቀጥታ I/O ጊዜዎች በመዝግብ ጊዜ የግሙጅ ዶሲሪ ይረጋጋሉ፡ በ `HIO_BENCH_DIRECT_DIR` የተመረጠው ዶሲሪ ቅድሚያ ይይዛል እና ባጠቃቀ፣ ሲሌላኛም በቅድሚያ ስርዓት ጊዜያዊ ዶሲሪ፣ `/var/tmp` እና አሁን ያለው ዶሲሪ ይፈትሳሉ፤ `O_DIRECT` (Linux) / `F_NOCACHE` (macOS) / `FILE_FLAG_NO_BUFFERING` (Windows) ማንኛውም ሲያትር ይፈላል፣ በጣም ቁልፍ ወደ ፔጅ ካች ተመላሽ ሆነው `direct = true` ተብሎ አይቀመጥም። `compio` በLinux ላይ `reactor` መስኩ `io_uring` ይመዘገባል።

`meta.profile` በ `Runtime::profile()` እና `Runtime::cap()` የተጠቀሱ እውነተኛ ዋጋዎችን ያስመዝናል፣ `preset` ደግሞ የተጠየቀውን profile ያስመዝናል። Fields: `preset` (`balanced` / `latency` / `throughput` / `low_memory`)፣ `page_byte` እና `io_align`፣ `perf_cpu_cnt` / `eff_cpu_cnt`፣ `max_blocking`፣ `sq_cap`፣ `poll_mode` እና `poll_us`፣ `net_busy_poll_us`፣ `napi`፣ እና capability bits `cap_sqpoll` / `cap_iopoll` / `cap_napi`። ኒውክሌር ካገፋ ወይም ያወሰደ `SqPoll` / `IoPoll` / NAPI በ fallback ውስጥ `interrupt` እና `napi = false` ይታያሉ፣ የተጠየቀውን ዋጋ እውነት ተብሎ አይጻፍም።

በአንድ ማሽን ውስጥ በ `direct`፣ ገጽፈ ብዛት፣ `preset`፣ `page_byte`፣ `poll_mode` / `poll_us`፣ `net_busy_poll_us`፣ `napi`፣ ባህሪያት ቢት፣ `sq_cap` እና `max_blocking` ሁሉም ተመሳሳይ ሆኖ የተመረጠው ጉጥብ ውስጥ የፍጥነት ጥራት ይቀላቀላል፣ ቀጥታ I/O ከፔጅ ካች፣ ከአንድ-ገጽፈ ከብዙ-ገጽፈ፣ ወይም ከተለያዩ የሃርድዌር ደረጃዎች ጊዜዎች በአንድ አማካይ ውስጥ አይቀላቀሉም።

የክብራ-ማሽን ጠቀላቋ እንደገና ከማሽን-ያልተገናኘ ውጤት-ቅል (ስኬኖ፣ `direct`፣ ገጽፈ ብዛት፣ `preset`፣ ፖሊንግ ፖሊሲ፣ NAPI እና ባህሪያት ቢት) ይቀላቀላል፣ `page_byte`፣ `sq_cap`፣ `max_blocking` በቦታ ፍጥነት ቅል ብቻ ይሠራሉ፤ ስለዚህ የተለያዩ ማሽኖች የፔጅ መጠን ወይም የሬን ዝቅ ሲሆኑም ወደ አንድ ጂኦሜትሪክ አማካይ ሊቀላቀሉ ይችላሉ፣ ወደ ንጹህ አይለገጩም ብዙ ጉጥቦች አይሆኑም። `profile` የሌላቸው ተቋቋሚ ጊዜዎች ተመሳሳይ ስኬኖ ድህረጋ `hio` ጊዜ ጉጥብ ይከተላሉ፣ የመገናኛ ጉጥብ ገና ትክክል ይሆናል፤ ሙሉ ሆኖ `meta` ያልተቀጠበ የግጥም ካሽ በራሱ የሞላ-ድራ ጉጥብ ይገባል፣ ከማንኛውም በተፈጸመ ደረጃ አይቀላቀልም። `reqwest` እና `hyper` እያንዳንዱ በራሱ ጊዜ ይኖራል፣ በአንድ ከፍ-ሰሪ/ትላያ-ሰሪ ላይክህንት አይቀላቀልም። አጠቃላይ ዝርዝር ሁሉንም ጊዜዎች እና ሜታ-ዳታ ይቆጥባል፣ በሁኔታ ተመሳስኮ ለመገምገም በቂ ይሸፍናል።

### Hardware profiles እና NAPI comparison

`net/tcp_echo_64b` default `hio` row ካልተባለ በፀረፍ 3 explicit profile comparisons እና 1 NAPI comparison ይመዘናል፣ ሁሉም independent implementation suffix ይጠቀማሉ፣ ስለዚህ ያሉ default row ID እና row semantics ሳይቀየሩ፣ ወደ default average አይገቡም፡

- `hio-latency`：`.preset(ProfilePreset::Latency)`，የጊዜ ክብ ቅጥብን ያጭልና in-flight budgetን ያጠቃልላል；ጥቅሉ polling modeን አያጣምርም。
- `hio-throughput`፡ `.preset(ProfilePreset::Throughput)`፣ ring depth ከፍ ሲል in-flight budget ያግምታል።
- `hio-lowmem`፡ `.preset(ProfilePreset::LowMemory)`፣ ring depth እና blocking pool limit ይጥፋል።
- `hio-napi`፡ የተገኙ ራንታይም ደረጃ ይነጣጠራል፣ `napi = true` ይጥል እና ሶኬት busy-poll ክፍያ ይስጣል፣ በሥሪት ወቅት NAPI ይመዝገባል። Linux ብቻ እና ኒኤል መዝገብ ይቀበላል (በ `Runtime::profile().napi` እውነት) ሲሆን ብቻ ይለካል፤ ይልቁንም ዚህ ጊዜ በ `meta.skip_reason` ምክንያቱ ይመዘገባል፣ ወደ ዝርዝር ሰንጠረዥ አይገባም።

የላይቹ comparison rows default `hio` row ጋር በዝርዝር ቻርት ላይ በጥቅጥፋት ይታያሉ። Overview geometric mean competitor-identical group ውስጥ default rows ብቻ ይቆጠራል፣ profile እና NAPI rows ወደ default average አይገቡም።

Overview ሁሉንም comparable scenes እና categories geometric mean speedup ratio ይሰጣል፣ ከዚያም በscene-ቅደም ትርጉም በፍጥነት ከፍተኛ hio implementation፣ ከፍተኛ competitor እና ሁለቱም median latency ያሳያል። አንድ ማሽን ብቻ ውጤቶች ያሉት በትክክል የተሳሳሉ ማሽን ያሳያሉ፣ multi-host aggregation ሆኖ ጥቁል አይሆንም።

NAPI በድህረጋ ዝግ ነው፣ ከፍተኛ ደረጃም የመገናኛ ጊዜዎች ብቻ ይከተላል፤ ድህረጋ `RuntimeBuilder::new()` ገና `Balanced` ደረጃ ይከተላል። አዲስ የመገናኛ ጊዜዎች የመዝገብ ፍንጭ ይቀይራሉ፣ ውጤቶች ሲቀላቀሉ በሁሉም ማሽኖች በተመሳሳይ ሥሪት ሙሉ በሙል እንደገና መሥራት ያስፈልጋል።

## ሁኔታዎች

- `buf`፡ allocation/deallocation (64B ~ 1MB, 4 sizes)፣ handle clone፣ range view፣ write fill። `hio_buf` ከ `Vec` እና `bytes` ጋር ይነጻጸራል። Allocation፣ pool retrieval፣ range view እና `bytes`/`hio_buf` handle clone bytes አይተላለፉም፣ በሰከንድ operations ብቻ ይሰጣሉ፤ `Vec` full copy እና write fill ብቻ byte throughput ይሰጣሉ።
- `slab`፡ slot registration/deregistration እና hot-key lookup። `hio_slab` dense `Slab` ከgeneration check የሌውልዋት `slab` ጋር ይነጻጸራል፤ generation-ጋር `GenSlab` እና page-based `PagedSlab` ደግሳ ተመሳሳይ generation check ያላቸው `slotmap` ጋር ይነጻጸራሉ፣ protection layer overhead እና competitor generation safety cost ሁለቱም በተናጠል ይታያሉ።
- `queue`፡ አንድ-ገጽፈ ወረውረ፣ ክብራ-ኮር አንድ-ፕሮዳየር-አንድ-ኮንሰምር እና አራት-ፕሮዳየር-አራት-ኮንሰምር ፋን-ዳውት። 1024 አቅም ያለው `SpscRing`፣ `MpmcRing`፣ `OneSpsc` ከ `crossbeam-queue` `ArrayQueue` ጋር፣ አንድ-ፕሮዳየር-አንድ-ኮንሰምር ሬ ከ `rtrb` ጋር፤ ውሱጥ ያልሆኑ ክፍሎች ያላቸው `SpscSeg`፣ `MpmcSeg` ከ `SegQueue` ጋር። ክብራ-ኮር ስኬኖ በአንድ ቤች 65536 መልእክቶች፣ በቋሚ ቤች ጊዜ መለኪያ፣ ሰንጠረዥ ውስጥ የአንድ ጊዜ ጊዜ እና የመጨረሻ-ደረጃ ህዝብ ዚያ ኤች ጊዜ ነው፣ ትሉቅ ወደ በሰከንድ መልእክት ቁጥር ተቀይሯል። ክብራ-ኮር ቤች ለቋሚ የሥራ ገጽፈ ወርዲ ብቻ ተልእክቶች ይላካል፣ ገጽፎችን እንደገና አያሳርፍም።
- `spawn`፡ ባዶ ተልእክት ፈጣን ማጣቀሻ እና ማገናኛ፣ ምላሽ ወረውረ፣ 64 ተልእክቶች ብብ-ፈጠር፣ ክብራ-ኮር ግሬድ ሩቅ-ግብነት፣ አንድ-ጊዜ እና 64 ተዋጪ ብሎኪንግ ኦፍሎድ። `hio_exec` ከ `tokio` (አንድ-ገጽፈ እና ብዙ-ገጽፈ)፣ `smol`፣ `compio` ጋር፣ Linux ላይ `monoio` ተጨምሯል፤ `spawn/remote_wake` በ `hio_mesh::Sharded` በአራት ቋሚ ሽፍቶች መካከል ይተላለፋል፤ `spawn/blocking_round` እና `spawn/blocking_batch64` በ `hio_exec::spawn_blocking` ከ `tokio::task::spawn_blocking` ጋር፣ ሁለቱም ራንታይም ድህረጋ ብሎኪንግ ፖል ስፋት ይቆጥባሉ (hio ድህረጋ ላምዳ 16፣ tokio ድህረጋ 512)። ብዙ-ገጽፈ `tokio` ጊዜዎች በ `tokio::spawn` ብብ ተልእክቶችን በግብሩ ወደ work-stealing ሥራ-ገጽፎች ይላካሉ፣ በ `LocalSet` ላይ ጋገይት አያደርጉም።
- `timer`፡ ስለም ግንባታ ከኋላ ማቅረጽ፣ ሺ-ደረጃ ተዋጪ ስለም ብብ ወቅደት፣ ዝግ ሆኖ ባለው ጥያቄ timeout ፈጣን ጊዜ። ፈጣን-ጊዜ ስኬኖ (`timer/fire_batch_virtual`፣ hio እና ጊዜ የቆሰለው tokio) እና እውነተኛ ክፍ-ጊዜ ስኬኖ (`timer/fire_batch`፣ ሌሎቹ ራንታይሞች) የተለያዩ ስኬኖ ID ይጠቀማሉ፣ ገልጻ ከፊት ሁለቱንም ጊዜዎች በአንድ ንፅጽጽ አይገባም፤ እያንዳንዱ ስኬኖ `Work::Op` ብብ ቁጥር (ቤች × ተዋጪነት) በሁሉም ራንታይሞች አንድ ይቆያል።
- `sync`፡ uncontended mutex፣ read-write lock shared read እና exclusive write፣ semaphore፣ oneshot፣ bounded mpsc፣ notification ping-pong። `hio_sync` እና `tokio::sync` እያንዳንዳቸው ገና own runtime stack ይነጻጸራሉ።
- `signal`፡ በእያንዳንዱ round ራሱን signal ላኪ ወደ arrival መጠባበቅ፣ kernel delivery + runtime wake-up path መሳሳት። `hio_signal` `SIGUSR1` ይጠቀማል፣ `tokio::signal` `SIGUSR2` ይጠቀማል፣ የተለያዩ handler functions በአንድ process ውስጥ በአንድነት ሊሠሩ ይችላሉ፤ Unix ብቻ scene ይመዘናል።
- `chan`፡ ብሎኪንግ ሙሉ-ማትሪክስ እና ሁሉ-ገጽፈ ኤሲንክ ማትሪክስ።
  - ብሎኪንግ ማትሪክስ፡ አቅም 1፣ ውሱጥ 100፣ ውህደት፣ `spsc`፣ `mpsc` (1/2/4/8/16 ፕሮዳየር) እና `mpmc` (2/4/8/16 ተመጣጣኝ ፋን-ዳውት) ይጠቃል፣ ሌላ `select` (ፖሊንግ/ዘፈግፈግ/ቅድሚያ)፣ ክብደት-ባለው ብዙ-ማትሪክስ (`multiplex`)፣ ጠብቃ-ግድ እና ኤሲንክ `oneshot`።
  - ተቋቋሚዎች፡ `std`፣ `crossbeam-channel`፣ `flume`፣ `crossfire`፣ `kanal`፣ `async-channel`፤ `hio_chan` ሙሉ በሙሉ ተገብቷል። ብሎኪንግ ቤች ፕሮዳየር/ኮንሰምር በፕሮሰስ-ደረጃ የሥራ ገጽፈ ወርዲ ይኖራሉ፣ በቤች ውስጥ ተልእክቶች ብቻ ይተላለፋሉ።
  - አሲንክሮነስ ማትፊክስ `chan/rt_*`፡ `rt_spsc_b100`፣ `rt_mpsc4_b100`፣ `rt_mpmc4_b100`፣ `rt_select4_rr`፣ `rt_select4_typed_rr`፣ `rt_multiplex4`፣ `rt_oneshot`፣ `rt_spsc_local_b100`፣ `rt_mpsc4_local_b100`፣ እንዲሁም አቅም 1 ያላቸው መቀመጫ ሥርወተውልዶች `rt_spsc_park`፣ `rt_mpsc4_park` እና ግድግዳ ያልተመጣጠነ መጣጣጫ ሥርወተውልዶች `rt_spsc_park_asym`፣ `rt_mpsc4_park_asym` (ቤጎታ ስም `hio-chan-asym`)፣ ማዕድብ ሥርወተውልዶች ውስጥ ግድግዳ የሆነ SC መጣጣጫ `rt_spsc_b100_sc`፣ `rt_mpsc4_b100_sc` (ቤጎታ ስም `hio-chan-sc`)።
  - ማጣቀሻ ደረጃ፡ አቅም `<= 256` ሲሆን `bounded_async` በባህላዊነት ተመጣጣኝ SC ይገኛል፣ የማቆያ መስመሩ `_asym` ንጽጽር ግን ሌላኛውን ወገን ያገዛል፤ `./tool/benchGuard.js` በሁለት ቡድኖች መካከለኛ ሬሾ በመጠቀም የመመለሻ ወረፋ ይቆጣጠራል። `rt_select4_typed_rr` እና `rt_select4_rr` ተመሳሳይ ፕሮቶኮል እና መለኪያ አላቸው፣ አማራጭ-አሳኪያውን ወደ `TypedSelect` (`Select` ተመሳሳይ-ዓይነት የጂንስ ሽፋን) ብቻ ይቀይራል፣ ይህም የጂንስ ሽፋኑ ተጨማሪ ጫናን ሳይመጣ ለማረጋገጥ ነው፤ `rt_*_local_b100` `!Send` ባለቤት-ጫፍን ሲጠቀም በአንድ-ስርጭት `HioCore` ላይ ብቻ ይመዝገባል።
  - የተቋቋሚ መለኪያ፡ `hio_chan` ኤሲንክ ወገኖች በ `hio_exec` ላይ ይሠራሉ፣ `select` `SelectMode::Rr` ይጠቀማል፣ `multiplex` አራት የተናገለ ሬን ያላቸው `Multiplex` ይጠቀማል፣ `oneshot` ተፈጥሯዊ ስሪት ይጠቀማል፤ `tokio` spsc/mpsc `tokio::sync::mpsc` ይጠቀማል፣ `rt_select4_rr` እና `rt_multiplex4` ሁለቱም አራት የተናገለ ሻነል ላይ የሚተላለፍ መነሻ ያላቸው `tokio::select!` ናቸው (ማቋቋሚያ-ጠባቂ፣ መልእክት አይቀረውም)፣ `rt_oneshot` `tokio::sync::oneshot` ይጠቀማል፣ `rt_mpmc4_b100` mpsc ተቀባይ ክፍት-ቅዳ ማድረግ አይቻልም ስለዚህ ይፈላል፤ `async-channel`፣ `kanal` እና `crossfire` ተፈጥሯዊ አራት-ቀን ኤሲንክ select/multiplex የላቸውም፣ ተመጣጣኛቸው ጊዜዎች በእውነተኛ የተጣበቀ ትክክል `select` ይጠቀማሉ፣ `rt_oneshot` በየጋጀ የላኪያ ተልእክት ተቀባዩን ያቆይጋል፣ `async-channel`/`kanal` oneshot `bounded(1)` ተጠቅሞ አንድ-ክፍል ማስተላለፊያ ያስቀላል።
- `net`፡ ሎፕባክ TCP፣ UDP እና Unix ዶሚይን ስኬኖዎች።
  - ስኬኖዎች፡ 64B ኤቮ፣ 64 ግንኙነት ተዋጪ ኤቮ፣ 4KiB አራት-ቀን ፕሮክሲ፣ 64KiB ፓይፕ ፈሳሽ፣ ግንኙነት ግንባታ ፍጥነት፣ UDP ፒንግ-ፖንግ፣ 64 ፓኬት UDP ብብ፣ `net/udp_managed_64` (በተመሳሳይ ሎፕባክ ሰርቬር ላይ የተጫኖ ፖል-ፓኬት ተቀባይ እና ባህላዊ ተጠቃሚ-ቦሌን ተቀባይ ንፅጽጽ)፣ Unix ዶሚይን ኤቮ እና አራት-ኮር ኤቮ ግሬድ።
  - ተቋቋሚዎች፡ `std::net`፣ `tokio`፣ `smol`፣ `compio` (Linux ላይ `monoio` ተጨምሯል) እና `hio_tcp`/`hio_udp`/`hio_uds`።
  - አንድ-ገጽፈ ሞዴል፡ አንድ-ግንኙነት ኤቮ፣ አራት-ቀን ፕሮክሲ፣ UDP ፒንግ-ፖንግ፣ 64 ፓኬት UDP ብብ፣ ግንኙነት ግንባታ ፍጥነት (`net/tcp_echo_64b`፣ `net/tcp_proxy_4k`፣ `net/udp_pingpong`፣ `net/udp_batch_64`፣ `net/tcp_conn_rate`) እና ሁለት ፓይፕ ፈሳሾች (`net/tcp_pipe_64k`፣ `net/uds_echo_64k`) ተጠቃሚ እና ሰርቬር ተልእክቶችን በተመሳሳይ ራንታይም ገጽፈ ይጋራሉ፣ ከ `tokio`/`smol`/`compio` ተገላቢጦሽ ሞዴል ጋር ይስማማል፣ ክብራ-ገጽፈ ግብነት የሰሌዳ ጊዜ ወደ ንቅልት ባዶ አይገባም። `net/udp_batch_64` hio ጊዜዎች 1 ገጽፈ ብቻ ይጠቀማሉ፣ ሁለቱም ወገኖች ያል-ጣፋጭ ብብ-ተቀባይ ከ ቅባት ጋር ይቀጥላሉ፣ ወደ ሄ-ማቆየት አይገቡም።
  - የሁለት-ቱራን ሞዴል፦ 64 ግንኙነት ያለው የዳግም ማስተላለፊያ（`net/tcp_echo_multi_64`）እና `net/udp_managed_64` የተከናወነ/የተለመደ ሁለት መስመሮች ገለልተኛ የሰርቨር ቱራን ይጠብቃሉ፤ የhio ተግባር 2 ቱራን（1 ክላይንት + 1 ሰርቨር）ይሆናል፣ `std` መስመር ሁልጊዜ የሚሰራ የሥራ ስብስብ ይጠቀማል፣ በመጀመሪያው ሙከራ ወቅት በተመሳሳይ ጊዜ ለሚከናወኑት ተግባራት ብዛት መሠረት ቱራን ይፈጥራል፣ ከዚያ በኋላ በተከታታይ ባቶች ውስጥ እንደገና ይጠቀማል፣ የአንድ ኮርን አሲንክሮኒስ ሞዴል ብቻ ይለካል፣ ከተመሳሳይ የኮር ብዛት ያላቸው ሞዴሎች ጋር አይደመርም።
  - የተግባር መዋቅር፦ `bench/suite/src/case/net/scene.rs` የ`NetRt` አዳፕተር ትሬትን በመጠቀም እያንዳንዱን የሁኔታ አካል አንድ ጊዜ ብቻ ይጻፍል፤ `tokio`፣ `smol`፣ `std`፣ `compio`（በLinux ላይ `monoio`ም አለ）እያንዳንዳቸው የውሂብ ዓይነት እና የመልእክት ማስተላለፊያ አዳፕተሮችን ብቻ ይተግብራሉ፤ `hio` ግን ለራሱ የተለየ ቱራንና ግሪድ ስላለው ነጻ ተግባር ይጠብቃል፣ ቋሚዎችንና መዝገብን ብቻ ያጣጣራል።
  - የሕይወት ዑደት፦ በተረጋጋ ሁኔታ ላይ ለሚኖሩ ሁኔታዎች መዝገብ ወቅት የሩንታይም ሃንድል ብቻ ይፈጠራል፤ ሶኬት አይከፈትም ቱራንም አይፈጥርም። የመጀመሪያው `prep` ሰንሰለቱ ከተገነባ በኋላ በተከታታይ ባቶች ውስጥ እንደገና ይጠቀማል፤ በመወዳፅጃ ወቅት ግንኙነቶችን ይዘጋልና የሥራ ቱራኖችን ይመልሳል።
  - የፕሮቶኮል ስርዓተ ጥራት፡ hio ግንኙነት በቤት ግራፋት ይዘተላለፋል፤ ሁሉም TCP ሶኬት `TCP_NODELAY` ይነገባል፤ ሁሉም `write_all`፤ EOF በ `got == 0` ይፈተላል እና ይዘጋል።
- `fs`፡ 64MiB ተከታታይ ማንበብ (1MiB ቦሌን)፣ 4KiB ዘፈግፈግ ማንበብ (ሙቅ ፔጅ ካሽ)፣ 64MiB ተከታታይ ማጽፋት (1MiB ቦሌን)፣ ፋይል ግብ/ሻገር፣ 4×4KiB ብብ ቬክተር ማጽፋት፣ ሌላ hio ወገን 4KiB ቀጥታ ዘፈግፈግ ማንበብ፣ 4KiB ቀጥታ ዘፈግፈግ ማጽፋት እና QD=16 ከፍተኛ የቀጥታ ንቅልት ማንበብ።
  - ተቋቋሚዎች፡ `std::fs`፣ `tokio::fs`፣ `smol::fs`፣ `compio::fs` እና `hio_fs` በተመሳሳይ መሳሪያ ላይ ተነጻጸሩ።
  - ቦሌን እና ጽዳት፡ ቦሌኖች ከጊዜ ሴርክል ውጭ ቅድመ-ክፍፍል ይሠራሉ እና ከቤች በኩል ይደጋፋሉ፣ ማጽፊያ ግብ `truncate` በግሌነት ይገለጻል። ጊዜያዊ ፋይሎች በ RAII ጠብቃ ይጠፋሉ፡ ማጽፊያ ግብ ከጉዳዩ ሲለቀቅ፣ ተጋራ ዳታ ፋይል በሙሉ ምድረ-አቋራጭ ሳይጠፋ (panic ስርጭት ጨምሮ) በአንድ ላይ ይጠፋል። ስኬኖ ስም ውስጥ `1m`፣ `4k` ቦሌን ርዝማት ይገልጻሉ፤ ተከታታይ ማንበብ እና ማጽፋት እያንዳንዱ 64MiB ያንቀሳቅሳል።
- `req`፡ HTTP/1.1 እና HTTPS ቋሚ ግንኙነት ጥባት፣ 16 ተዋጪ ጥያቄ እና 64KiB መልስ-ጥቅል።
  - ተጠቃሚ፡ `hio::req`፣ ከፍ-ሰሪ ኤሲንክ `reqwest` (`resp.bytes().await`) እና ትላያ-ሰሪ `hyper 1.x`፤ ሰርቬር ከጊዜ ቤች ውጭ ቋሚ ነው፣ ኤሲንክ ተጠቃሚዎች ወደ ብሎኪንግ መጋጠሚያ አይመለሱም።
  - ፍትሃዊነት፦ `hyper` በtokio የአንድ ትሬድ (`hyper-ct`) እና 4 worker ባለብዙ ትሬድ (`hyper-mt`) ሁለት ስሪቶች አሉት፤ `hio`/`reqwest` ተመሳሳይ የሩጫ ጥቅል ሰርቨር፣ ተመሳሳይ የHTTP/1.1 የግንኙነት ዳግም አጠቃቀም እና ተመሳሳይ የTLS አቅራቢ (rustls + Graviola)ን ሲጠቀሙ session ticket ይዘጋል፤ `reqwest` እና `hyper` በተለያየ መልኩ ይመዘገባሉ፣ አይዋሃዱም። ለእያንዳንዱ ጥያቄ የቃጭ ጊዜ (`ns_med`) እና በሰከንድ የጥያቄዎች ብዛት ይዘገባል፤ ለትላልቅ የምላሽ ስብስቦች በባይት የሚለካ የመተላለፍ ፍጥነት ይቆጠራል።
- `tls`፡ TLS 1.3 ሙሉ ማወሃሄድ (`tls/handshake_full`)፣ ኪላ-መልሶ-መገንባት ማወሃሄድ (`tls/handshake_resume`)፣ 4KiB ኤቮ፣ 16MiB አንድ-አቅጣጫ ፈሳሽ። `hio_tls` በ `hio_tcp` ላይ ከ `tokio-rustls` ጋር ተነጻጸረ፤ ሰርቬር የጋገን ገጽፈ እና ራንታይም ይጠቀማል፣ ሙሉ-ማወሃሄድ ጉጥብ ኪላ-ሽፋን ይገዳዋል፣ መልሶ-መገንባት ጉጥብ ሰርቬር ሽፋን ያወጣል፣ ተጠቃሚ ተመሳሳይ ኪላ-ማግባት ይጠቀማል፤ ኤቮ እና አንድ-አቅጣጫ ፈሳሽ በመጀመሪያ ቤች ግንኙነት ሲገነባ ከቤች በኩል ሙቅ ግንኙነት ይደጋፋል፣ ጊዜ ትሉቅ ብቻ ይለካል፣ ማወሃሄድ ወደ እያንዳንዱ ሳምፕል አይቀላቀልም። ሁሉም ሶኬቶች `TCP_NODELAY` ተጭነዋል።
- `dns`፡ ጠቅልል መዝገብ ምርጫ፣ ሎፕባክ UDP ሙሉ-ግድግዳ ጥያቄ፣ 64 ተዋጪ አንድ-ስም ጥያቄ እና ንጹህ አስተግባራዊ ጥቅል-ፈንታ ማይክሮ-ብዜንችማርክ። `hio_dns` ከጣም ጥሬ `tokio` መሠረት ጋር፡ ምርጫ ስኬኖ ታጋሽ ሃሽ ሰንጠረዥ ዝቅተኛ-ግድግዳ ያደርጋል፣ ጥያቄ ስኬኖ ካሽ ዝግ፣ ትክክለኛ አስተግባር፣ ላኪያ እና ፈንታ ብቻ ይለካል፤ `dns/singleflight_64` hio 64 ተጠቃቸዎችን ወደ አንድ በጉዞ-ላይ ጥያቄ እንደሚጣመር ያረጋግጣል፣ tokio መሠረት 64 ዳታግራሞች ይላካል። `dns/codec_encode_query` እና `dns/codec_decode_reply_a4` ተመሳሳይ ስም እና ተመሳሳይ አራት A መዝገብ ጽሑፍ ይጠቀማሉ፣ `hio_dns` ስታክ-ላይ ጥቅል-ፈንታ ከ `hickory-proto` 0.26 ጋር ይነጻጸራል። `hickory-resolver` ሁለተኛ ካሽ/ትሉቅ/ሲንግልፍላይ ድህረጋዎች ተለያዩ የሙሉ ኤሲንክ DNS ስታክ ያስገባል፣ ስለዚህ ገና አይገባም።
- `mock`፡ `hio_mock` full-path echo regression እና chaos overhead ratio፣ competitors የሉም።

## የውህደት መገምገሚያ

trait የግባ-ገብ ገጽ ነው፡ ሲንክ ስኬኖዎች `SyncCase` ይገልጻሉ፣ ኤሲንክ ስኬኖዎች በ `Drive` አዳፕተር ላይ አንድ ጊዜ ተጽፈው በሁሉም ራንታይሞች ይፈጸማሉ፣ ሻነል ቤብሊዮተክስ በቶፖሎጂ `ChanLib` (ብሎኪንግ)፣ `MpmcLib` (ብዙ-ተቀባይ) ወይም ተጋራ `RtLib` (ኤሲንክ ወገኖች፣ ብሎኪንግ እና `rt` ማትሪክስ አንድ ፍሌወር ይጋራሉ) ይገልጻሉ። ተቋቋሚዎች በ `bench-ቤብሊዮተክ-ስም` ባህሪ በየራሱ ይቆራሉ፣ `bench` ባህሪ ሁሉን ይጠቃል፤ `monoio` በLinux `bench-monoio` ባህሪ ውስጥ ብቻ ይገነባል፣ ወደ Darwin/Windows የጭነት ማዕቀጫ አይገባም።

በዚህ ማሽን ላይ ፈጣን ድግግሞሽ፦

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

ብዜንችማርክ ባይናሪ በ `bench` ግንባታ ደረጃ ይሠራል፡ Cargo ለ bench ግብ `panic = "unwind"` ይገዳዋል፣ `release` ደረጃ ግን `panic = "abort"` ይጠቀማል።

`--filter` በscene name፣ `--imp` በimplementation name substring filtering፣ stackable። Single implementation ለ `sample`፣ `perf` profiling ጋር ቀላል ግንዛቤ። `--exact` ሁለቱን full-string equality ወደ: some scene names companion scene prefix (`chan/rt_spsc_b100` እና asymmetric SC forced `chan/rt_spsc_b100_sc`)፣ substring filtering በእርግጥ 2 rows ይምረጣል፣ process-level count ለrow split አይችልም፣ full-string match ብቻ single row ማግኘት ይችላል። `--sec` single timing sample target seconds ይገልጻል፣ 0.001 ወደ 1 ብቻ ይቀበላል፣ out-of-range direct error exit፣ silent truncation አይሆንም፤ filtering ከገና testable cases ወደ zero ከጠፋ non-zero exit code እና wider `--filter` retry hint ይሰጣል።

በ `--out` የተመደበው ገልጻ ፋይል ከእያንዳንዱ ጉዳይ ሲጨርስ እንደገና ይጻፋል፣ አንድ ጉዳይ ሲቆዝ ከተጠናቀቁት ጉዳዮች በፋይሉ ውስጥ ይቆያሉ፣ ከዓይነት-ዋጋ እንደገና የተሥሩ ውጤቶች ሊቀላቀሉ ይችላሉ፤ ትክክለኛ መውጣት ብቻ ሙሉ ምድረ-አቋራጭ እንደሆነ ይረጋግጣል፣ አጋኝ ግን በመውጣት ኮድ እና የመዝገብ ፍንጭ ውጤቱ ጠቋሚ እንደሆነ ይወስናል።

አንድ-ጠቅ ፈተና እና የጽሑፍ አቀራረብ (የሂሳብ ዝርዝር በ `~/.config/action/bench.js` ውስጥ የተላከ ንድፈ-ጽሑፍ ሲሆን፤ `--local` ብቻ ሲሰላ ይህ ቅጂ አይፈልግም)፦

```sh
./bench/suite/bench/bench.js                        # ሁሉም ማሽኖች
./bench/suite/bench/bench.js --local                # የአካባቢውን ማሽን ብቻ ማዘመን (በነባሪ hostname ይወስዳል)
./bench/suite/bench/bench.js --local c1             # c1 የሚባለውን የአካባቢው ማሽን ካሽ ብቻ ማዘመን (ወይም --local --name c1)
./bench/suite/bench/bench.js --host n1,sea          # የተመለከቱትን ማሽኖች ብቻ እንደገና ማስኬድ እና የሌሎች ማሽኖችን ካሽ ማዋሃድ
./bench/suite/bench/bench.js --local c1 --offline   # --offline ከማንኛውም ሁነታ ጋር ሊጠቀም ይችላል፤ S3 ማውጣትን ይዘጋል እና የአሁኑን SVG ሊንኮች ይጠብቃል
./bench/suite/bench/bench.js --render --offline     # ካሽን ብቻ በመጠቀም ግራፎችንና ሰነዶችን እንደገና ማቀረጽ
```

እያንዳንዱ ሂሳብ ገና-ገና ይሰራል፡ አንዱ ከጠበቀ በቀሩ ሂሳቦች ላይ ሳይጎዳ፣ ያልተሳካው ሂሳብ ያለ ውጤት ግዛትን በአሁኑ ገጸ-ጽሑፍ ላይ አይጸልፍም፤ አካላዊ ማሻሻያ (`--local` / `--host`) በባህላዊነት የቀሩ ሂሳቦችን መኖሪያ ካሽ ይጠብቃል እና ከአቀራረብ በኋላ ያቀራረባቸውን ያጣምራል። የLinux ሂሳቦች በባህላዊነት የመጀመሪያ-ጊዜ `glibc` (`unknown-linux-gnu`) ለመገንባት እና ለመሥራት ይጠቀማሉ፣ የ`musl` አክረዛ ለፍሰት ውሂብ ይገባ እንዳይሆን ለማስቀጠን። ያልተሳኩ ሂሳቦች ካሉ፣ ስክፕቱ ከአቀራረብ በኋላ የግድያ ምክንያቶችን ይጠቀሳል እና በልዕዝዥ ኮድ ይወጣል።

## ፕሮሰስ ደረጃ ማረጋገጫ

`./tool/perfAudit.js` steady-state median ውጤቶች የሚመልሱትን evidence ይሰበስበል፣ output ወደ `target/perf/<run_id>/<host>/` fixed፣ exit ወይም signal ሲከተል temporary directory cleanup፡

```sh
./tool/perfAudit.js hyperfine   # Cold start: net/tcp_conn_rate እና fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` በመጀመሪያ `sync; echo 3 > /proc/sys/vm/drop_caches` ን እንደ `--prepare` ይጠቀማል፤ ኒውክለስ ሲከላከል ወደ ረጅም ቅድመ-ሙቀት ይቀንሳል፤ `asm` የ `hio --bench audit_atomic` ውጤትን ከገነባ በኋላ `objdump` በመጠቀም የተተዉ ምልክት የማሽን ኮድ ያውጣል (ግቡን ለመቀየር `--package`/`--bench`/`--example` መጠቀም ይቻላል)፤ `mca` ተመሳሳይ ምልክትን `llvm-mca` ለማስገባት ያስገባል እና የቆማ ሰንጠረዥ ያስገነባል፤ `strace` የ `epoll_wait`/`io_uring_enter`/`read`/`write` ወዘተ ሲስተም ጥሪያዎችን ጊዜ ያቆጥራል። `--runs` አዎንታዊ ፍጹም ቁጥር እንደሆነ ይረጋገጣል፣ `--warmup` አሉታዊ ያልሆነ ፍጹም ቁጥር እንደሆነ ይረጋገጣል፣ `--symbol` በኮማ መጣራት ከፍጸመ በኋላ ቢያንስ አንድ ምልክት መተርከት ያስፈልጋል፤ በእውነት የሚሰሩ ርዕስ ትእዛዞች ብቻ ተመጣጣኝ ውጤት ንድፍ-ዶስያ ይፈጥራሉ። መሣሪያው በቦታ ላይ የገና ማጭበርበር ያስፈልገታል፤ ርቀት ማሽኖች አሁን አንድ ዋና መንገድ የለ፣ በ SSH በኩል በግብዶች ላይ በገና ማከናወን ይቻላል (`tool/testRun.js` ወዘተ የመሥራት መቀመጫዎች ግና ወደ `perfAudit.js` አልተገናኙም፣ በኋላ እንደገና ይገናኛሉ)።

## ክብደት ነጻ የአንድ መጠን ሥራ

`./tool/insBench.js` `perf stat` በ scene ክንዝ work ያገባል፣ ክንዝ time ይሳሳል፡ neighbor processes, turbo frequency እና frequency cap `ns_med` በ 20-30 percentage points push ይችላሉ፣ instruction count ግን አይቀይርም። ስለዚህ "change truly more efficient" ሲገመግም ይህን ይጠቀማል፣ "user how long wait" ሲገመግም `ns_med` ይጠቀማል።

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` ሙሉውን የብዜንችማርክ ፕሮሰስ ይሸፍናል፡ ቅድመ-ጭነት፣ ማስተካከያ እና ጊዜ ሳምፕሎች ሁሉ በተመሳሳይ ጊዜ ይሠራሉ፣ ስለዚህ መሣሪያው በ `hio_bench` የሳምፕል መዋቅር (`iter`፣ `lat_iter`፣ `retry_cnt`) በመጠቀም ፕሮሰሱ በእውነት የሠራቸውን አካላት ቁጥር ይተሥራል፣ ከዚያ ወደ በእያንዳንዱ መልእክት (ወይም በእያንዳንዱ ባዮት፣ በእያንዳንዱ ኦፐሬሽን) እንስትራ ቁጥር፣ ሳይክል ቁጥር፣ ቅርንጫፍ ቁጥር፣ ቅርንጫፍ ስህተት እና L1 ጉዳት ይቀይራል። `--repeat` መሃል ይቀዳጃል እና በጭብጭቶች መካከል የፍራክሽን ኮፊሽንቴንት ይሰጣል፤ በተመሳሳይ ግንባታ ውስጥ የእንስትራ ቁጥር ድጎ�lteር መለኪያ ልዩነት ትንሽ ነው፣ ክብራ-ኪላ ሳይታ ካል-ማስተካከያ ከፍታ ሲለያዩ ትንሽ ሥርዓት-ጭማቂ ይኖራል። `--base` መሠረት እና ጊዜያዊ ባይናሪ በየዙር ይቀያየራሉ፣ ከአንድ-ዙር ተከታታይ ሥራ ጋር ሲነጻጸር ለማንፈሳት ከፍተኛ ደረጃ ይቀር።

`--check` ተፈጥሯዊ የራስ ግምገማ ይሥራል። አቅጣጫ፡ `TypedSelect` `Select` ገደብ ስፋት ነው፤ ሁለቱ ሥዕላት በአንድ መለኪያ ቁጥር ተገዳጅ ውስጥ መጠጋጋት አለባቸው፤ የተገላቢጦሽ ማፈሻ መንገድ ተሻሽሎ ከገባ በኋላ፣ ቁጥር እና ዑደት ቁጥር ማቀነስ ይገባቸዋል፣ እና ከ `ns_med` ለውጥ አቅጣጫ ተጣጣፊ መሆን አለባቸው።

Benchmark filter default substring matching፣ count process-level ስለሆነ single row ሳሳት ብቻ፡ multi-row hit ሲከሰት tool automatic `--exact` retry ይገባል፣ still no match error፣ diluted wrong numbers አይሰጥም። `perf_event_paranoid` ከፍ ያለ ሲሆን እንዲሁ error exit፣ silent 0 return አይሆንም።

## መለኪያዎች

እያንዳንዱ ንብርብር ጀምሮ ድጋሚ ውጤት ቁጥርን እስከ አንድ ቡድን የመለኪያ ጥለላን ሙሉት ድረስ ያስተካክላል፣ ከዚያም አራት-አሦት ናሙሳትን በጊዜ ይለካል፤ መካከለኛ፣ መካከለኛ ፍጹም ልዩነት፣ P05፣ P95ን ያቀርባል፣ እንዲሁም ከነጠሎ 128 ጥብቅ አወልድ ፈተና የተገኙ P50 / P99 / P999 ድንበራዊ ጅምሮችን። አንድ ጥብቅ አወልድ ከፕላቶ ሰዓት አሃዝ ያነሰ ከሆነ፣ ፈተናው በቡድን ውስጥ ምንጮችን በጭሮ ይለካና ወደ አንድ አወልድ ይቀይራል፤ ቡድን ማዕቀፍ በ `lat_iter` ይቀደፋል፣ ናኖሰኮንድ ደረጃ ድርጊቶች ወደ 0 ተቆጣጣሪ ሆኖ መቀመጡን ይከለክላል። ቋሚ ቡድን ሁኔታ (ለምሳሌ ሙሉ ፋይል ምርመራ) ንጽጽፍ አወልድን ማከፋፈል ስለማይቻል፣ የሙሉ ቡድን ናሙሳት ላይ ያለውን ወሰን ይጠቀማል እና ሜዶቹን ሙሉ ያደርጋል (`lat_iter` 0)። ንቅርኳሽ በ `Work` አሃዞች ይሰጣል፡ ጂባይት ሥርዓቶች ብፍንዳን ይሰጣሉ፣ መልእክት ሥርዓቶች msg/s ይሰጣሉ፣ ድርጊት ሥርዓቶች ጂባይት ፍጥነትን አይወሰዱም። የናሙሳት ፍጹም ልዩነት ከመካከለኛ 10% ከሚብል፣ ወይም P95 ከመካከለኛ 1.5 እጥፍ (ሚቸፈፈ ግባታ) ከሚብል፣ በጣም ሁለት ቡድኖች ድጋሚ ይለካሉና ትንሽ ትርጓሜ ያለው ቡድን ይመረጣል፤ ድጋሚ ግምት ቁጥር በሥርዓት ይመዝገባል፣ ሙላት መሣሪያ ጊዜያዊ ማስታገብያ ስለማይበኝ። አንድ ሁኔታ ለብዙ hio ስሪቶች ከተመዘገበ፣ ስሌት ውጤት ቀጣይነቱ ከፍተኛውን ከተሻለ ጠረፍ አይነት ጋር ያነጻጸራል። አስቀዳሚነት ወደ ደካማ ፈጸማ ይሄዳል፣ ጠንካራ ፈጸማ ጥራት ያለው JSON ለሰብሪያ ማንቆቅሮ መጻጸር ይጸንባል።

ተለያየ አኒ ማዕከል የሚያገናወዙ መዋጫ ሚናዎች ሁኔታ ጆሮ አስተዳደር ሃላፊነት በአገልጋይ ሥርዓት የተወሰደ ነው፣ አንድ ስሪት በሁለት ግልጽ የሚለያዩ የማስገባት ሁኔታዎች ውስጥ በረግታ ሊቀመጥ ይችላል፣ አንድ ዙር መካከለኛ ይሁን በጭማሪ ይለዋወጣል። ከ 2 እጥፍ ያነሰ ልዩነት በአንድ ዙር ውጤት ላይ ማወሰን አይመሰገንም፣ ድጋሚ ሰብሪያ ገብቶ ወይም `--sec`ን ቀስቶ ከዚያ ያነጻጸሩ።

${ ./bench/detail.md }
