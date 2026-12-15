#![cfg_attr(all(target_arch = "xtensa", target_os = "none"), no_std)]
#![cfg_attr(all(target_arch = "xtensa", target_os = "none"), no_main)]

#[cfg(not(all(target_arch = "xtensa", target_os = "none")))]
#[allow(clippy::missing_const_for_fn)]
fn main() {}

#[cfg(all(target_arch = "xtensa", target_os = "none"))]
#[allow(unsafe_code)]
#[expect(
    clippy::large_futures,
    reason = "TLS buffers live on the heap; the async task state is still large"
)]
#[expect(
    clippy::future_not_send,
    reason = "ESP32 embassy executor is single-threaded"
)]
mod firmware {
    extern crate alloc;

    use alloc::vec;

    use embassy_executor::Spawner;
    use embassy_net::dns::DnsSocket;
    use embassy_net::tcp::client::{TcpClient, TcpClientState};
    use embassy_net::{Runner, StackResources};
    use embassy_time::{Duration, Instant, Timer};
    use embedded_graphics::geometry::Point;
    use esp_hal::clock::CpuClock;
    use esp_hal::gpio::{Input, InputConfig, Pin, Pull};
    use esp_hal::rng::Rng;
    use esp_hal::time::Rate;
    use esp_hal::timer::timg::TimerGroup;
    use esp_hub75::framebuffer::bitplane::plain::DmaFrameBuffer;
    use esp_hub75::framebuffer::compute_rows;
    use esp_hub75::{Color, Hub75, Hub75Config, Hub75Error, Hub75Pins16};
    use esp_radio::wifi::sta::StationConfig;
    use esp_radio::wifi::{
        AuthenticationMethodConfig, Config, ControllerConfig, Interface, PowerSaveMode,
        WifiController,
    };
    use reqwless::client::{HttpClient, TlsConfig, TlsVerify};
    use reqwless::request::{Method, RequestBuilder as _};
    use ticker_esp::{elegoo_esp32_wroom_pins, paint_frame, PanelPixels, EDGE_URL, USER_AGENT};
    use ticker_pico::{
        decode_edge_response, diagnostic_flash_for, format_bearer_header, render_frame,
        DisplayState, EdgePollError, Rgb8, DIAGNOSTIC_FLASH_MS,
    };

    esp_bootloader_esp_idf::esp_app_desc!();

    const POLL_INTERVAL: Duration = Duration::from_secs(60);
    const ROWS: usize = 32;
    const COLS: usize = 64;
    const NROWS: usize = compute_rows(ROWS);
    const PLANES: usize = 6;
    const RATE: Rate = Rate::from_mhz(10);
    const WIFI_SSID: Option<&str> = option_env!("WIFI_SSID");
    const WIFI_PASSWORD: Option<&str> = option_env!("WIFI_PASSWORD");
    const API_KEY: Option<&str> = option_env!("THAMESLINK_TICKER_API_KEY");

    type PanelBuffer = DmaFrameBuffer<NROWS, COLS, PLANES>;

    const fn firmware_pins_match_map() {
        let pins = elegoo_esp32_wroom_pins();
        assert!(pins.r1 == 25 && pins.g1 == 26 && pins.b1 == 27);
        assert!(pins.r2 == 14 && pins.g2 == 13 && pins.b2 == 21);
        assert!(pins.addr0 == 23 && pins.addr1 == 22 && pins.addr2 == 19 && pins.addr3 == 18);
        assert!(pins.addr4 == 32 && pins.clock == 5 && pins.latch == 17 && pins.blank == 16);
        assert!(pins.button == 4);
    }

    const _: () = firmware_pins_match_map();

    macro_rules! mk_static {
        ($t:ty, $val:expr) => {{
            static STATIC_CELL: static_cell::StaticCell<$t> = static_cell::StaticCell::new();
            STATIC_CELL.uninit().write($val)
        }};
    }

    struct PanelAdapter<'a>(&'a mut PanelBuffer);

    impl PanelPixels for PanelAdapter<'_> {
        fn clear(&mut self) {
            self.0.erase();
        }

        fn set_rgb(&mut self, x: usize, y: usize, color: Rgb8) {
            let Ok(x) = i32::try_from(x) else {
                return;
            };
            let Ok(y) = i32::try_from(y) else {
                return;
            };
            let _ = self
                .0
                .set_pixel(Point::new(x, y), Color::new(color.r, color.g, color.b));
        }
    }

    fn draw_state(fb: &mut PanelBuffer, state: &DisplayState) {
        paint_frame(&render_frame(state), &mut PanelAdapter(fb));
    }

    fn reuse_after_swap(
        result: Result<&'static mut PanelBuffer, (Hub75Error, &'static mut PanelBuffer)>,
    ) -> &'static mut PanelBuffer {
        match result {
            Ok(next) => next,
            Err((err, next)) => {
                log::warn!("hub75 transfer failed: {err:?}");
                next
            }
        }
    }

    fn show(
        hub75: &Hub75<
            PanelBuffer,
            Hub75Pins16<'_>,
            esp_hal::peripherals::I2S0<'_>,
            esp_hal::peripherals::DMA_I2S0<'_>,
        >,
        fb: &'static mut PanelBuffer,
        state: &DisplayState,
    ) -> &'static mut PanelBuffer {
        draw_state(fb, state);
        match hub75.swap(fb) {
            Ok(transfer) => reuse_after_swap(transfer.wait()),
            Err((err, next)) => {
                log::warn!("hub75 swap failed: {err:?}");
                next
            }
        }
    }

    fn station(ssid: &str, password: &str) -> Option<Config> {
        let ssid = ssid.try_into().ok()?;
        let password = password.try_into().ok()?;
        Some(Config::Station(
            StationConfig::default()
                .with_ssid(ssid)
                .with_authentication(AuthenticationMethodConfig::Wpa2Personal(password)),
        ))
    }

    async fn park() -> ! {
        loop {
            Timer::after(Duration::from_secs(10)).await;
        }
    }

    #[embassy_executor::task]
    async fn connection(mut controller: WifiController<'static>) {
        log::info!("wifi connection task started");
        loop {
            match controller.connect_async().await {
                Ok(info) => {
                    log::info!("wifi connected: {info:?}");
                    let info = controller.wait_for_disconnect_async().await.ok();
                    log::info!("wifi disconnected: {info:?}");
                }
                Err(err) => log::warn!("wifi connect failed: {err:?}"),
            }
            Timer::after(Duration::from_secs(5)).await;
        }
    }

    #[embassy_executor::task]
    async fn net_task(mut runner: Runner<'static, Interface<'static>>) {
        runner.run().await;
    }

    async fn poll_payload(
        tcp: &TcpClient<'static, 1, 4096, 4096>,
        dns: &DnsSocket<'static>,
        api_key: &str,
        seed: u64,
    ) -> Result<DisplayState, EdgePollError> {
        let auth = format_bearer_header(api_key)?;
        let mut tls_read = vec![0_u8; 16_384];
        let mut tls_write = vec![0_u8; 16_384];
        let mut rx_buf = vec![0_u8; 8_192];
        let tls = TlsConfig::new(
            seed,
            tls_read.as_mut_slice(),
            tls_write.as_mut_slice(),
            TlsVerify::None,
        );
        let mut client = HttpClient::new_with_tls(tcp, dns, tls);
        let request = client
            .request(Method::GET, EDGE_URL)
            .await
            .map_err(|_| EdgePollError::Transport)?;
        let headers = [("Authorization", auth.as_str()), ("User-Agent", USER_AGENT)];
        let mut request = request.headers(&headers);
        let response = request
            .send(rx_buf.as_mut_slice())
            .await
            .map_err(|_| EdgePollError::Transport)?;
        let status = response.status.0;
        let body = response
            .body()
            .read_to_end()
            .await
            .map_err(|_| EdgePollError::Buffer)?;
        let payload = decode_edge_response(status, body)?;
        let evaluated = payload.evaluate();
        let state = if cfg!(feature = "always-display") {
            DisplayState::debug_fallback(&payload)
        } else {
            DisplayState::from_evaluated(&evaluated)
        };
        Ok(state)
    }

    #[esp_hal::main]
    async fn main(spawner: Spawner) -> ! {
        let peripherals = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
        esp_log::init_uart!(peripherals);
        log::info!("ticker-esp booting (ELEGOO ESP32-WROOM-32)");

        esp_alloc::heap_allocator!(#[ram(reclaimed)] size: esp_bootloader_esp_idf::RECLAIMED_MEMORY_SIZE);
        esp_alloc::heap_allocator!(size: 64 * 1024);

        let timg0 = TimerGroup::new(peripherals.TIMG0);
        esp_rtos::start(timg0.timer0);

        let fb0 = mk_static!(PanelBuffer, PanelBuffer::new());
        let mut fb = mk_static!(PanelBuffer, PanelBuffer::new());
        let tx_descriptors = esp_hub75::hub75_dma_descriptors!(PanelBuffer);
        let pins = Hub75Pins16 {
            red1: peripherals.GPIO25.degrade(),
            grn1: peripherals.GPIO26.degrade(),
            blu1: peripherals.GPIO27.degrade(),
            red2: peripherals.GPIO14.degrade(),
            grn2: peripherals.GPIO13.degrade(),
            blu2: peripherals.GPIO21.degrade(),
            addr0: peripherals.GPIO23.degrade(),
            addr1: peripherals.GPIO22.degrade(),
            addr2: peripherals.GPIO19.degrade(),
            addr3: peripherals.GPIO18.degrade(),
            addr4: peripherals.GPIO32.degrade(),
            blank: peripherals.GPIO16.degrade(),
            clock: peripherals.GPIO5.degrade(),
            latch: peripherals.GPIO17.degrade(),
        };
        let hub75 = match Hub75::new(
            peripherals.I2S0,
            pins,
            peripherals.DMA_I2S0,
            tx_descriptors,
            Hub75Config::new().with_frequency(RATE),
            &*fb0,
        ) {
            Ok(hub75) => hub75,
            Err(err) => {
                log::error!("hub75 init failed: {err:?}");
                park().await;
            }
        };
        let mut button = Input::new(
            peripherals.GPIO4,
            InputConfig::default().with_pull(Pull::Up),
        );

        let (Some(ssid), Some(password), Some(api_key)) = (WIFI_SSID, WIFI_PASSWORD, API_KEY)
        else {
            log::error!(
                "missing build-time secrets: set WIFI_SSID, WIFI_PASSWORD, and THAMESLINK_TICKER_API_KEY"
            );
            fb = show(
                &hub75,
                fb,
                &diagnostic_flash_for(Err(EdgePollError::Unauthorized)),
            );
            let _ = fb;
            park().await;
        };
        let Some(wifi) = station(ssid, password) else {
            log::error!("WIFI_SSID or WIFI_PASSWORD does not fit the ESP32 station config");
            fb = show(
                &hub75,
                fb,
                &diagnostic_flash_for(Err(EdgePollError::Unauthorized)),
            );
            let _ = fb;
            park().await;
        };

        let wifi_interface = Interface::station();
        let mut controller = match WifiController::new(
            peripherals.WIFI,
            ControllerConfig::default().with_initial_config(wifi),
        ) {
            Ok(controller) => controller,
            Err(err) => {
                log::error!("wifi init failed: {err:?}");
                park().await;
            }
        };
        if let Err(err) = controller.set_power_saving(PowerSaveMode::None) {
            log::warn!("wifi power-save unchanged: {err:?}");
        }

        let rng = Rng::new();
        let seed = (u64::from(rng.random()) << 32) | u64::from(rng.random());
        let (stack, runner) = embassy_net::new(
            wifi_interface,
            embassy_net::Config::dhcpv4(Default::default()),
            mk_static!(StackResources<4>, StackResources::<4>::new()),
            seed,
        );
        match connection(controller) {
            Ok(token) => {
                if spawner.spawn(token).is_err() {
                    log::error!("failed to spawn wifi connection");
                    park().await;
                }
            }
            Err(()) => {
                log::error!("failed to build wifi connection task");
                park().await;
            }
        }
        match net_task(runner) {
            Ok(token) => {
                if spawner.spawn(token).is_err() {
                    log::error!("failed to spawn network stack");
                    park().await;
                }
            }
            Err(()) => {
                log::error!("failed to build network task");
                park().await;
            }
        }

        stack.wait_config_up().await;
        if let Some(config) = stack.config_v4() {
            log::info!("DHCP IP: {}", config.address);
        }

        let tcp = TcpClient::new(
            stack,
            mk_static!(
                TcpClientState<1, 4096, 4096>,
                TcpClientState::<1, 4096, 4096>::new()
            ),
        );
        let dns = DnsSocket::new(stack);
        let mut latest = DisplayState::blank();
        let mut last_poll_ok = false;
        let mut next_poll = Instant::now();

        loop {
            if button.is_low() {
                Timer::after(Duration::from_millis(40)).await;
                if button.is_low() {
                    let outcome = if last_poll_ok {
                        Ok(())
                    } else {
                        Err(EdgePollError::Transport)
                    };
                    fb = show(&hub75, fb, &diagnostic_flash_for(outcome));
                    Timer::after(Duration::from_millis(u64::from(DIAGNOSTIC_FLASH_MS))).await;
                    fb = show(&hub75, fb, &latest);
                    while button.is_low() {
                        Timer::after(Duration::from_millis(20)).await;
                    }
                }
            }

            if Instant::now() >= next_poll {
                match poll_payload(&tcp, &dns, api_key, seed).await {
                    Ok(state) => {
                        last_poll_ok = true;
                        latest = state;
                        fb = show(&hub75, fb, &latest);
                    }
                    Err(err) => {
                        last_poll_ok = false;
                        log::warn!("edge poll failed: {err:?}");
                    }
                }
                next_poll = Instant::now() + POLL_INTERVAL;
            }

            Timer::after(Duration::from_millis(50)).await;
        }
    }
}
