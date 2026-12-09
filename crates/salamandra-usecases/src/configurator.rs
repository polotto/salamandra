//! O que a tela faz com o mouse: ler, gravar, restaurar e trocar de perfil.

use std::collections::BTreeMap;
use std::sync::Mutex;

use salamandra_driver_redragon::defaults::factory_profile_for;
use salamandra_driver_redragon::{map, DeviceSpec, Error, MacroEvent, Mouse, Profile, Transport};
use serde::{Deserialize, Serialize};

use crate::ports::{Files, MouseGateway};

const PROFILE_FORMAT: &str = "salamandra-profile";

/// O modelo conectado, para a tela adaptar DPI, botões e o aviso de "não testado".
#[derive(Serialize)]
pub struct ModelInfo {
    id: &'static str,
    name: &'static str,
    vendor_id: u16,
    product_id: u16,
    /// Versão do dispositivo (`bcdDevice`); o mesmo PID cobre modelos diferentes.
    release: Option<u16>,
    tested: bool,
    source: &'static str,
    buttons: Vec<usize>,
    dpi_values: Vec<u32>,
    macro_slots: usize,
    led_modes: Vec<&'static str>,
}

impl ModelInfo {
    fn of(spec: &DeviceSpec, release: Option<u16>) -> Self {
        Self {
            id: spec.id,
            name: spec.name,
            vendor_id: spec.vendor_id,
            product_id: spec.product_id,
            release,
            tested: spec.is_tested(),
            source: spec.source,
            buttons: spec.buttons.to_vec(),
            dpi_values: spec.dpi.values(),
            macro_slots: spec.macro_slots,
            led_modes: spec.led.modes().to_vec(),
        }
    }
}

#[derive(Serialize)]
pub struct Snapshot {
    pub model: ModelInfo,
    pub active_profile: usize,
    pub profiles: Vec<Profile>,
    pub macros: Vec<Vec<MacroEvent>>,
}

/// Arquivo de um perfil: formato próprio em JSON, com versão.
#[derive(Serialize, Deserialize)]
struct ProfileFile {
    format: String,
    version: u32,
    profile: Profile,
}

pub struct Configurator<G: MouseGateway> {
    gateway: G,
    mouse: Mutex<Option<Mouse<G::Link>>>,
    /// Perfis como estão no mouse, para gravar só o que mudou.
    loaded: Mutex<Vec<Profile>>,
    /// Modelo escolhido quando há mais de um mouse conectado.
    preferred: Mutex<Option<String>>,
}

impl<G: MouseGateway> Configurator<G> {
    pub fn new(gateway: G) -> Self {
        Self {
            gateway,
            mouse: Mutex::new(None),
            loaded: Mutex::new(Vec::new()),
            preferred: Mutex::new(None),
        }
    }

    pub fn preferred(&self) -> Option<String> {
        self.preferred.lock().ok().and_then(|p| p.clone())
    }

    pub fn connected(&self) -> Result<Vec<&'static DeviceSpec>, Error> {
        self.gateway.connected()
    }

    /// Lê o mouse. Com `model`, passa a usar esse modelo.
    /// O estado só muda depois da leitura dar certo: em falha, segue o mouse anterior.
    pub fn connect(&self, model: Option<String>) -> Result<Snapshot, Error> {
        let wanted = match model {
            Some(id) if !self.is_plugged(&id)? => {
                // Não é "mouse não encontrado": o mouse atual segue em uso.
                return Err(Error::Invalid(format!(
                    "o mouse {id} não está mais conectado"
                )));
            }
            Some(id) => Some(id),
            None => self.preferred(),
        };
        let choice = self.gateway.pick(wanted.as_deref());
        let mut mouse = self.gateway.open(choice.as_deref())?;
        let snapshot = read_all(&mut mouse)?;
        // Guarda o modelo aberto de fato, para reabrir sempre o mesmo e nunca outro.
        *lock(&self.preferred)? = Some(mouse.spec().id.to_string());
        *lock(&self.mouse)? = Some(mouse);
        self.remember(&snapshot)?;
        Ok(snapshot)
    }

    pub fn save_profile(&self, index: usize, profile: Profile) -> Result<Profile, Error> {
        let old = lock(&self.loaded)?
            .get(index)
            .cloned()
            .ok_or_else(|| Error::Invalid("perfil inválido".into()))?;
        let fresh = self.with_mouse(|m| {
            m.update_profile(index, &old, &profile)?;
            m.profile(index)
        })?;
        lock(&self.loaded)?[index] = fresh.clone();
        Ok(fresh)
    }

    pub fn set_active_profile(&self, index: usize) -> Result<usize, Error> {
        self.with_mouse(|m| {
            m.set_active_profile(index)?;
            m.active_profile()
        })
    }

    pub fn set_macro(&self, index: usize, events: &[MacroEvent]) -> Result<Vec<MacroEvent>, Error> {
        self.with_mouse(|m| {
            m.set_macro(index, events)?;
            m.macro_events(index)
        })
    }

    pub fn factory_defaults(&self, index: usize) -> Result<Profile, Error> {
        if index >= map::PROFILE_COUNT {
            return Err(Error::Invalid("perfil inválido".into()));
        }
        self.with_mouse(|m| Ok(factory_profile_for(m.spec(), index)))
    }

    /// Os 5 perfis voltam para o padrão de fábrica.
    pub fn reset_all(&self) -> Result<Snapshot, Error> {
        let snapshot = self.with_mouse(|m| {
            for p in 0..map::PROFILE_COUNT {
                let old = m.profile(p)?;
                let spec = m.spec();
                m.update_profile(p, &old, &factory_profile_for(spec, p))?;
            }
            read_all(m)
        })?;
        self.remember(&snapshot)?;
        Ok(snapshot)
    }

    pub fn backup(&self, files: &impl Files, path: &str) -> Result<(), Error> {
        let data = self.with_mouse(|m| m.backup())?;
        files.write(path, &to_json(&data)?)
    }

    pub fn restore(&self, files: &impl Files, path: &str) -> Result<Snapshot, Error> {
        let data: BTreeMap<String, String> = serde_json::from_str(&required(files, path)?)
            .map_err(|_| Error::Invalid("arquivo de backup inválido".into()))?;
        let snapshot = self.with_mouse(|m| {
            m.restore(&data)?;
            read_all(m)
        })?;
        self.remember(&snapshot)?;
        Ok(snapshot)
    }

    pub fn export_profile(
        &self,
        files: &impl Files,
        path: &str,
        profile: Profile,
    ) -> Result<(), Error> {
        let file = ProfileFile {
            format: PROFILE_FORMAT.into(),
            version: 1,
            profile,
        };
        files.write(path, &to_json(&file)?)
    }

    pub fn import_profile(&self, files: &impl Files, path: &str) -> Result<Profile, Error> {
        let spec = self.with_mouse(|m| Ok(m.spec()))?;
        let invalid = |msg: &str| Error::Invalid(msg.into());
        let file: ProfileFile = serde_json::from_str(&required(files, path)?)
            .map_err(|_| invalid("arquivo de perfil inválido"))?;
        if file.format != PROFILE_FORMAT || file.version != 1 {
            return Err(invalid("arquivo de perfil de outro formato ou versão"));
        }
        if file.profile.buttons.len() != map::BUTTON_COUNT {
            return Err(invalid("arquivo de perfil com número errado de botões"));
        }
        file.profile.validate_for(spec)?;
        Ok(file.profile)
    }

    fn is_plugged(&self, id: &str) -> Result<bool, Error> {
        let connected = self.gateway.connected()?;
        Ok(connected.iter().any(|m| m.id.eq_ignore_ascii_case(id)))
    }

    /// Roda `f` com o mouse aberto (abre se preciso). Reabre sempre o modelo escolhido
    /// e nunca troca de mouse sozinho: quem troca é `connect`, que relê os perfis. Em
    /// falha de comunicação, descarta a conexão para a próxima chamada reabrir.
    fn with_mouse<R>(
        &self,
        f: impl FnOnce(&mut Mouse<G::Link>) -> Result<R, Error>,
    ) -> Result<R, Error> {
        let preferred = self.preferred();
        let mut guard = lock(&self.mouse)?;
        if guard.is_none() {
            if let Some(id) = &preferred {
                if !self.is_plugged(id)? {
                    return Err(Error::NotFound);
                }
            }
            *guard = Some(self.gateway.open(preferred.as_deref())?);
        }
        let result = f(guard.as_mut().ok_or(Error::NotFound)?);
        if let Err(Error::Io(_)) = &result {
            *guard = None;
        }
        result
    }

    fn remember(&self, snapshot: &Snapshot) -> Result<(), Error> {
        *lock(&self.loaded)? = snapshot.profiles.clone();
        Ok(())
    }
}

fn read_all<T: Transport>(mouse: &mut Mouse<T>) -> Result<Snapshot, Error> {
    let release = mouse.transport_mut().release();
    Ok(Snapshot {
        model: ModelInfo::of(mouse.spec(), release),
        active_profile: mouse.active_profile()?,
        profiles: (0..map::PROFILE_COUNT)
            .map(|p| mouse.profile(p))
            .collect::<Result<_, _>>()?,
        // Posição que o modelo não tem fica vazia, sem ler.
        macros: (0..map::MACRO_COUNT)
            .map(|i| {
                if i < mouse.spec().macro_slots {
                    mouse.macro_events(i)
                } else {
                    Ok(Vec::new())
                }
            })
            .collect::<Result<_, _>>()?,
    })
}

fn lock<T>(mutex: &Mutex<T>) -> Result<std::sync::MutexGuard<'_, T>, Error> {
    mutex.lock().map_err(|e| Error::Io(e.to_string()))
}

fn to_json(value: &impl Serialize) -> Result<String, Error> {
    serde_json::to_string_pretty(value).map_err(|e| Error::Invalid(e.to_string()))
}

fn required(files: &impl Files, path: &str) -> Result<String, Error> {
    files
        .read(path)?
        .ok_or_else(|| Error::Io(format!("{path}: arquivo não encontrado")))
}
