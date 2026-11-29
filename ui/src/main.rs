#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bot_process;
mod config;
mod controller;
mod ui_xaml;

use std::cell::RefCell;
use std::sync::Arc;

use naui_winui3::bootstrap::{PackageDependency, Version};
use naui_winui3::Microsoft::UI::Xaml::Controls::XamlControlsResources;
use naui_winui3::Microsoft::UI::Xaml::Markup::{
    IXamlMetadataProvider, IXamlMetadataProvider_Impl, IXamlType, XamlReader, XmlnsDefinition,
};
use naui_winui3::Microsoft::UI::Xaml::Media::MicaBackdrop;
use naui_winui3::Microsoft::UI::Xaml::XamlTypeInfo::XamlControlsXamlMetaDataProvider;
use naui_winui3::Microsoft::UI::Xaml::{
    Application, ApplicationInitializationCallback, FrameworkElement, IApplicationFactory,
    IApplicationOverrides, IApplicationOverrides_Impl, LaunchActivatedEventArgs, ResourceDictionary,
    UIElement, Window,
};
use naui_winui3::Windows::UI::Xaml::Interop::TypeName;
use naui_winui3::{init_apartment, ApartmentType, ChildClass, Compose, CreateInstanceFn};
use windows::Graphics::SizeInt32;
use windows_core::imp::WeakRefCount;
use windows_core::{implement, Array, IInspectable_Vtbl, Interface, Ref, Result, HSTRING};

use crate::bot_process::BotManager;
use crate::config::find_bot_root;
use crate::controller::DashboardUi;
use crate::ui_xaml::MAIN_WINDOW_XAML;

#[implement(IApplicationOverrides, IXamlMetadataProvider)]
struct App {
    provider: XamlControlsXamlMetaDataProvider,
    manager: Arc<BotManager>,
    window: RefCell<Option<Window>>,
    dashboard: RefCell<Option<Arc<DashboardUi>>>,
}

impl IXamlMetadataProvider_Impl for App_Impl {
    fn GetXamlType(&self, r#type: &TypeName) -> Result<IXamlType> {
        self.provider.GetXamlType(r#type)
    }

    fn GetXamlTypeByFullName(&self, full_name: &HSTRING) -> Result<IXamlType> {
        self.provider.GetXamlTypeByFullName(full_name)
    }

    fn GetXmlnsDefinitions(&self) -> Result<Array<XmlnsDefinition>> {
        self.provider.GetXmlnsDefinitions()
    }
}

impl ChildClass for App {
    type BaseType = Application;
    type FactoryInterface = IApplicationFactory;

    fn create_interface_fn(
        vtable: &<Self::FactoryInterface as Interface>::Vtable,
    ) -> CreateInstanceFn {
        vtable.CreateInstance
    }

    fn identity_vtable(outer: &mut Self::Outer) -> &mut &'static IInspectable_Vtbl {
        &mut outer.identity
    }

    fn ref_count(outer: &Self::Outer) -> &WeakRefCount {
        &outer.count
    }

    fn into_outer(self) -> Self::Outer {
        App::into_outer(self)
    }
}

impl IApplicationOverrides_Impl for App_Impl {
    fn OnLaunched(&self, _args: Ref<'_, LaunchActivatedEventArgs>) -> Result<()> {
        if let Err(e) = self.on_launched_inner() {
            eprintln!("[WinUI3] OnLaunched error: {e:?}");
            return Err(e);
        }
        Ok(())
    }
}

impl App_Impl {
    fn on_launched_inner(&self) -> Result<()> {
        // Load WinUI 3 Fluent Control Styles
        if let Ok(app) = Application::Current() {
            if let Ok(resources) = app.Resources() {
                if let Ok(merged) = resources.MergedDictionaries() {
                    if let Ok(xaml_res) = XamlControlsResources::new() {
                        if let Ok(dict) = xaml_res.cast::<ResourceDictionary>() {
                            let _ = merged.Append(&dict);
                        }
                    }
                }
            }
        }

        let window = Window::new()?;
        window.SetTitle(&HSTRING::from("Nue McBot"))?;

        // Enable Windows 11 Mica Backdrop
        if let Ok(mica) = MicaBackdrop::new() {
            let _ = window.SetSystemBackdrop(&mica);
        }

        // Load handcrafted Minecraft-aesthetic XAML tree
        let root_obj = XamlReader::Load(&HSTRING::from(MAIN_WINDOW_XAML.trim()))?;
        let root_el: UIElement = root_obj.cast()?;
        let root_fe: FrameworkElement = root_obj.cast()?;

        window.SetContent(&root_el)?;

        // Custom dark title bar with drag region
        let _ = window.SetExtendsContentIntoTitleBar(true);
        if let Ok(title_bar_obj) = root_fe.FindName(&HSTRING::from("AppTitleBar")) {
            if let Ok(title_bar_ui) = title_bar_obj.cast::<UIElement>() {
                let _ = window.SetTitleBar(&title_bar_ui);
            }
        }

        // Resize to spacious 1180x760 dashboard and ensure visible
        if let Ok(app_window) = window.AppWindow() {
            let _ = app_window.Resize(SizeInt32 {
                Width: 1180,
                Height: 760,
            });
            let _ = app_window.Show();
        }

        // Bind controller & live telemetry
        let ui = DashboardUi::bind(&root_fe, Arc::clone(&self.manager))?;
        *self.dashboard.borrow_mut() = Some(ui);
        *self.window.borrow_mut() = Some(window.clone());

        window.Activate()?;
        if let Ok(native) = window.cast::<naui_winui3::IWindowNative>() {
            if let Ok(hwnd) = unsafe { native.WindowHandle() } {
                unsafe {
                    use windows::Win32::UI::WindowsAndMessaging::{
                        SetForegroundWindow, ShowWindow, SW_SHOWNORMAL,
                    };
                    let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
                    let _ = SetForegroundWindow(hwnd);
                }
            }
        }
        Ok(())
    }
}

fn attach_windows_app_runtime() -> Result<PackageDependency> {
    let mut last_err = None;
    for &version in Version::ALL {
        match PackageDependency::initialize(version) {
            Ok(dep) => return Ok(dep),
            Err(e) => last_err = Some(e),
        }
    }
    Err(last_err.unwrap_or_else(|| windows_core::Error::from_hresult(windows_core::HRESULT(-1))))
}

fn main() -> Result<()> {
    init_apartment(ApartmentType::SingleThreaded)?;

    // Dynamically attach installed Windows App SDK runtime (1.7 / 1.8 / 2.x)
    let _runtime = attach_windows_app_runtime()?;

    let bot_root = find_bot_root();
    let manager = Arc::new(BotManager::new(bot_root));
    let manager_for_app = Arc::clone(&manager);

    Application::Start(&ApplicationInitializationCallback::new(move |_| {
        XamlControlsXamlMetaDataProvider::Initialize()?;
        let provider = XamlControlsXamlMetaDataProvider::new()?;
        let app = Compose::compose(App {
            provider,
            manager: Arc::clone(&manager_for_app),
            window: RefCell::new(None),
            dashboard: RefCell::new(None),
        })?;
        // Keep the composed Application alive for the duration of the XAML message loop.
        std::mem::forget(app);
        Ok(())
    }))?;

    // Ensure child node process is cleanly terminated when window closes
    manager.stop();
    Ok(())
}
