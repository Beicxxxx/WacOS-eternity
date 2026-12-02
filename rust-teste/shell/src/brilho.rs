//! brilho.cpp: o brilho da tela do notebook na Ilha (issue #39). As teclas de brilho não chegam como teclas (o firmware
//! muda direto); uma thread espera o evento do WMI (root\WMI, WmiMonitorBrightnessEvent) e manda o valor para a Ilha.
//! Num PC de mesa a consulta falha e a thread sai.

use comum::windows::core::*;
use comum::windows::Win32::System::Com::*;
use comum::windows::Win32::System::Wmi::*;

use crate::{ilha, log, shell};

pub fn start() {
    if shell::foto() {
        return;
    }
    std::thread::spawn(|| unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
            return;
        }
        let r = (|| -> Result<IEnumWbemClassObject> {
            let loc: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
            let sv = loc.ConnectServer(&BSTR::from("ROOT\\WMI"), &BSTR::new(), &BSTR::new(), &BSTR::new(), 0, &BSTR::new(), None)?;
            CoSetProxyBlanket(&sv, 10, 0, None, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE, None, EOAC_NONE)?;
            sv.ExecNotificationQuery(&BSTR::from("WQL"), &BSTR::from("SELECT * FROM WmiMonitorBrightnessEvent"), WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY, None)
        })();
        let en = match r {
            Ok(e) => {
                log!("brilho: vigiando o brilho da tela (WMI)");
                e
            }
            Err(e) => {
                log!("brilho: sem tela com brilho pelo WMI ({e}); a Ilha não mostra o brilho");
                CoUninitialize();
                return;
            }
        };
        loop {
            let mut o = [None];
            let mut n = 0u32;
            let hr = en.Next(WBEM_INFINITE, &mut o, &mut n);
            if hr.is_err() {
                log!("brilho: a vigia parou ({hr:?})");
                break;
            }
            let Some(obj) = o[0].take() else { continue };
            let mut v = VARIANT::default();
            if obj.Get(w!("Brightness"), 0, &mut v, None, None).is_ok() {
                // o valor vem como byte (VT_UI1); a conversão do VARIANT para i32 trata os tipos inteiros
                if let Ok(i) = i32::try_from(&v) {
                    ilha::brilho(i.clamp(0, 100));
                }
            }
        }
        CoUninitialize();
    });
}
