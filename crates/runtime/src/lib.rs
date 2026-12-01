use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::Hash;
use std::rc::{Rc, Weak};

type SignalId = usize;
type EffectId = usize;

struct EffectInner {
    active: bool,
    closure: Box<dyn FnMut()>,
}

struct RuntimeState {
    next_signal_id: SignalId,
    next_effect_id: EffectId,
    subscriptions: HashMap<SignalId, Vec<EffectId>>,
    effect_dependencies: HashMap<EffectId, Vec<SignalId>>,
    effect_owners: HashMap<EffectId, Weak<RefCell<EffectInner>>>,
    effect_stack: Vec<EffectId>,
    running_effects: Vec<EffectId>,
    batch_depth: usize,
    queued_effects: VecDeque<EffectId>,
    queued_set: HashSet<EffectId>,
}

impl RuntimeState {
    fn new() -> Self {
        Self {
            next_signal_id: 1,
            next_effect_id: 1,
            subscriptions: HashMap::new(),
            effect_dependencies: HashMap::new(),
            effect_owners: HashMap::new(),
            effect_stack: Vec::new(),
            running_effects: Vec::new(),
            batch_depth: 0,
            queued_effects: VecDeque::new(),
            queued_set: HashSet::new(),
        }
    }

    fn allocate_signal_id(&mut self) -> SignalId {
        let id = self.next_signal_id;
        self.next_signal_id += 1;
        id
    }

    fn allocate_effect_id(&mut self) -> EffectId {
        let id = self.next_effect_id;
        self.next_effect_id += 1;
        id
    }

    fn track_dependency(&mut self, effect_id: EffectId, signal_id: SignalId) {
        let dependencies = self.effect_dependencies.entry(effect_id).or_default();
        if !dependencies.contains(&signal_id) {
            dependencies.push(signal_id);
        }
        let subscribers = self.subscriptions.entry(signal_id).or_default();
        if !subscribers.contains(&effect_id) {
            subscribers.push(effect_id);
        }
    }

    fn unsubscribe_effect(&mut self, effect_id: EffectId) {
        if let Some(signal_ids) = self.effect_dependencies.remove(&effect_id) {
            for signal_id in signal_ids {
                if let Some(effect_ids) = self.subscriptions.get_mut(&signal_id) {
                    effect_ids.retain(|subscriber| *subscriber != effect_id);
                }
            }
        }
    }

    fn dispose_effect(&mut self, effect_id: EffectId) {
        self.unsubscribe_effect(effect_id);
        self.effect_owners.remove(&effect_id);
        if self.queued_set.remove(&effect_id) {
            self.queued_effects.retain(|queued| *queued != effect_id);
        }
    }
}

thread_local! {
    static RUNTIME: RefCell<RuntimeState> = RefCell::new(RuntimeState::new());
}

#[cfg(debug_assertions)]
thread_local! {
    static REACTIVE_TRACE: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

#[cfg(debug_assertions)]
pub fn take_reactive_trace() -> Vec<String> {
    REACTIVE_TRACE.with(|trace| std::mem::take(&mut *trace.borrow_mut()))
}

#[cfg(debug_assertions)]
pub fn clear_reactive_trace() {
    REACTIVE_TRACE.with(|trace| trace.borrow_mut().clear());
}

#[cfg(debug_assertions)]
fn trace_effect(effect_id: EffectId) {
    REACTIVE_TRACE.with(|trace| trace.borrow_mut().push(format!("effect:{effect_id}:run")));
}

fn with_runtime<T>(operation: impl FnOnce(&mut RuntimeState) -> T) -> T {
    RUNTIME.with(|runtime| operation(&mut runtime.borrow_mut()))
}

#[derive(Debug)]
pub struct Signal<T> {
    id: SignalId,
    value: Rc<RefCell<T>>,
}

impl<T> Clone for Signal<T> {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            value: Rc::clone(&self.value),
        }
    }
}

impl<T: Clone> Signal<T> {
    pub fn get(&self) -> T {
        let value = self.value.borrow().clone();
        if let Some(effect_id) = with_runtime(|runtime| runtime.effect_stack.last().copied()) {
            with_runtime(|runtime| runtime.track_dependency(effect_id, self.id));
        }
        value
    }

    pub fn set(&self, value: T) {
        *self.value.borrow_mut() = value;
        let subscribers = with_runtime(|runtime| {
            runtime
                .subscriptions
                .get(&self.id)
                .cloned()
                .unwrap_or_default()
        });
        for effect_id in subscribers {
            enqueue_or_run(effect_id);
        }
    }

    pub fn update(&self, operation: impl FnOnce(&mut T)) {
        let mut value = self.value.borrow_mut();
        operation(&mut value);
        drop(value);
        let subscribers = with_runtime(|runtime| {
            runtime
                .subscriptions
                .get(&self.id)
                .cloned()
                .unwrap_or_default()
        });
        for effect_id in subscribers {
            enqueue_or_run(effect_id);
        }
    }
}

pub fn signal<T>(initial: T) -> Signal<T> {
    let id = with_runtime(RuntimeState::allocate_signal_id);
    Signal {
        id,
        value: Rc::new(RefCell::new(initial)),
    }
}

fn enqueue_or_run(effect_id: EffectId) {
    let is_batching = with_runtime(|runtime| {
        if runtime.batch_depth > 0 {
            if runtime.queued_set.insert(effect_id) {
                runtime.queued_effects.push_back(effect_id);
            }
            true
        } else {
            false
        }
    });
    if !is_batching {
        rerun_effect(effect_id);
    }
}

pub fn batch(operation: impl FnOnce()) {
    with_runtime(|runtime| runtime.batch_depth += 1);
    operation();
    let should_flush = with_runtime(|runtime| {
        runtime.batch_depth = runtime.batch_depth.saturating_sub(1);
        runtime.batch_depth == 0
    });
    if should_flush {
        flush();
    }
}

fn flush() {
    loop {
        let next = with_runtime(|runtime| {
            let id = runtime.queued_effects.pop_front();
            if let Some(effect_id) = id {
                runtime.queued_set.remove(&effect_id);
            }
            id
        });
        let Some(effect_id) = next else {
            break;
        };
        rerun_effect(effect_id);
    }
}

pub struct Effect {
    id: EffectId,
    inner: Rc<RefCell<EffectInner>>,
}

impl Effect {
    pub fn new(closure: impl FnMut() + 'static) -> Self {
        let id = with_runtime(RuntimeState::allocate_effect_id);
        let inner = Rc::new(RefCell::new(EffectInner {
            active: true,
            closure: Box::new(closure),
        }));
        with_runtime(|runtime| {
            runtime.effect_owners.insert(id, Rc::downgrade(&inner));
        });
        let effect = Self { id, inner };
        rerun_effect(id);
        effect
    }

    pub fn dispose(&mut self) {
        let disposed = with_runtime(|runtime| {
            runtime.unsubscribe_effect(self.id);
            runtime.effect_owners.remove(&self.id);
            true
        });
        if disposed {
            self.inner.borrow_mut().active = false;
        }
    }

    pub fn is_active(&self) -> bool {
        self.inner.borrow().active
    }
}

pub struct Derived<T> {
    output: Signal<T>,
    effect: Effect,
}

impl<T: Clone + PartialEq + 'static> Derived<T> {
    pub fn new(compute: impl Fn() -> T + 'static) -> Self {
        let initial = compute();
        let output = signal(initial);
        let output_for_effect = output.clone();
        let effect = Effect::new(move || {
            let next = compute();
            let changed = *output_for_effect.value.borrow() != next;
            if changed {
                output_for_effect.set(next);
            }
        });
        Self { output, effect }
    }

    pub fn get(&self) -> T {
        self.output.get()
    }

    pub fn dispose(&mut self) {
        self.effect.dispose();
    }
}

pub fn derived<T: Clone + PartialEq + 'static>(compute: impl Fn() -> T + 'static) -> Derived<T> {
    Derived::new(compute)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum KeyedOp<K> {
    Reuse(K),
    Insert(K),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KeyedPlan<K> {
    pub removed: Vec<K>,
    pub operations: Vec<KeyedOp<K>>,
}

pub fn plan_keyed_list_diff<K>(previous: &[K], next: &[K]) -> KeyedPlan<K>
where
    K: Eq + Hash + Clone,
{
    let next_set: HashSet<&K> = next.iter().collect();
    let prev_set: HashSet<&K> = previous.iter().collect();
    let removed = previous
        .iter()
        .filter(|key| !next_set.contains(*key))
        .cloned()
        .collect();
    let operations = next
        .iter()
        .map(|key| {
            if prev_set.contains(key) {
                KeyedOp::Reuse(key.clone())
            } else {
                KeyedOp::Insert(key.clone())
            }
        })
        .collect();
    KeyedPlan {
        removed,
        operations,
    }
}

impl Drop for Effect {
    fn drop(&mut self) {
        with_runtime(|runtime| runtime.dispose_effect(self.id));
    }
}

fn rerun_effect(effect_id: EffectId) {
    let should_run = with_runtime(|runtime| {
        if runtime.running_effects.contains(&effect_id) {
            return false;
        }
        let Some(owner) = runtime.effect_owners.get(&effect_id) else {
            return false;
        };
        let Some(owner) = owner.upgrade() else {
            runtime.effect_owners.remove(&effect_id);
            return false;
        };
        if !owner.borrow().active {
            return false;
        }
        runtime.unsubscribe_effect(effect_id);
        runtime.running_effects.push(effect_id);
        runtime.effect_stack.push(effect_id);
        true
    });
    if !should_run {
        return;
    }
    #[cfg(debug_assertions)]
    trace_effect(effect_id);

    let owner = with_runtime(|runtime| {
        runtime
            .effect_owners
            .get(&effect_id)
            .and_then(Weak::upgrade)
    });
    if let Some(owner) = owner {
        owner.borrow_mut().closure.as_mut()();
    }

    with_runtime(|runtime| {
        runtime.effect_stack.pop();
        runtime
            .running_effects
            .retain(|running| *running != effect_id);
    });
}

pub trait Lifecycle {
    fn dispose(&mut self);
    fn is_disposed(&self) -> bool;
}

pub struct Component<P = ()> {
    props: P,
    effects: Vec<Effect>,
    children: Vec<Box<dyn Lifecycle>>,
    cleanups: Vec<Option<Box<dyn FnOnce()>>>,
    events: HashMap<String, Box<dyn FnMut()>>,
    disposed: bool,
}

impl<P> Component<P> {
    pub fn new(props: P) -> Self {
        Self {
            props,
            effects: Vec::new(),
            children: Vec::new(),
            cleanups: Vec::new(),
            events: HashMap::new(),
            disposed: false,
        }
    }

    pub fn props(&self) -> &P {
        &self.props
    }

    pub fn track_effect(&mut self, effect: Effect) {
        if self.disposed {
            let mut effect = effect;
            effect.dispose();
        } else {
            self.effects.push(effect);
        }
    }

    pub fn add_child<C>(&mut self, child: C)
    where
        C: Lifecycle + 'static,
    {
        if self.disposed {
            let mut child = child;
            child.dispose();
        } else {
            self.children.push(Box::new(child));
        }
    }

    pub fn add_cleanup(&mut self, cleanup: impl FnOnce() + 'static) {
        if self.disposed {
            cleanup();
        } else {
            self.cleanups.push(Some(Box::new(cleanup)));
        }
    }

    pub fn on_event(&mut self, name: impl Into<String>, callback: impl FnMut() + 'static) {
        self.events.insert(name.into(), Box::new(callback));
    }

    pub fn emit_event(&mut self, name: &str) {
        if self.disposed {
            return;
        }
        if let Some(callback) = self.events.get_mut(name) {
            callback();
        }
    }

    pub fn is_disposed(&self) -> bool {
        self.disposed
    }
}

impl<P> Lifecycle for Component<P> {
    fn dispose(&mut self) {
        if self.disposed {
            return;
        }
        self.disposed = true;
        self.events.clear();
        for child in &mut self.children {
            child.dispose();
        }
        self.children.clear();
        for effect in &mut self.effects {
            effect.dispose();
        }
        self.effects.clear();
        for cleanup in &mut self.cleanups {
            if let Some(cleanup) = cleanup.take() {
                cleanup();
            }
        }
    }

    fn is_disposed(&self) -> bool {
        self.disposed
    }
}

impl<P> Drop for Component<P> {
    fn drop(&mut self) {
        if !self.disposed {
            <Self as Lifecycle>::dispose(self);
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub mod dom {
    use super::{Effect, KeyedOp, plan_keyed_list_diff};
    use crate::Signal;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::hash::Hash;
    use std::rc::Rc;
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};
    use web_sys::{Document, Element, Event, EventTarget, HtmlElement, Node, Text};

    pub fn document() -> Document {
        web_sys::window()
            .expect("FastUI requires a window")
            .document()
            .expect("FastUI requires a document")
    }

    pub fn create_element(name: &str) -> Element {
        document()
            .create_element(name)
            .expect("createElement should succeed")
    }

    pub fn create_text(value: &str) -> Text {
        document().create_text_node(value)
    }

    pub fn set_attribute(element: &Element, name: &str, value: &str) {
        let _ = element.set_attribute(name, value);
    }

    pub fn bind_attribute<T>(element: Element, name: String, signal: Signal<T>) -> Effect
    where
        T: Clone + ToString + 'static,
    {
        Effect::new(move || set_attribute(&element, &name, &signal.get().to_string()))
    }

    pub fn set_property(element: &Element, name: &str, value: JsValue) {
        let _ = js_sys::Reflect::set(element, &JsValue::from_str(name), &value);
    }

    pub fn bind_property<T>(element: Element, name: String, signal: Signal<T>) -> Effect
    where
        T: Clone + ToString + 'static,
    {
        Effect::new(move || {
            set_property(
                &element,
                &name,
                JsValue::from_str(&signal.get().to_string()),
            )
        })
    }

    pub fn bind_boolean_property(element: Element, name: String, signal: Signal<bool>) -> Effect {
        Effect::new(move || set_property(&element, &name, JsValue::from_bool(signal.get())))
    }

    pub fn bind_text<T>(node: Text, signal: Signal<T>) -> Effect
    where
        T: Clone + ToString + 'static,
    {
        Effect::new(move || node.set_data(&signal.get().to_string()))
    }

    pub fn toggle_class(element: &Element, class_name: &str, active: bool) {
        let list = element.class_list();
        if active {
            let _ = list.add_1(class_name);
        } else {
            let _ = list.remove_1(class_name);
        }
    }

    pub fn bind_class(element: Element, class_name: String, signal: Signal<bool>) -> Effect {
        Effect::new(move || toggle_class(&element, &class_name, signal.get()))
    }

    pub fn set_style(element: &HtmlElement, property: &str, value: &str) {
        let _ = element.style().set_property(property, value);
    }

    pub fn bind_style<T>(element: HtmlElement, property: String, signal: Signal<T>) -> Effect
    where
        T: Clone + ToString + 'static,
    {
        Effect::new(move || set_style(&element, &property, &signal.get().to_string()))
    }

    pub struct EventBinding {
        target: EventTarget,
        event_name: String,
        closure: Closure<dyn FnMut(Event)>,
    }

    impl EventBinding {
        pub fn on(
            target: EventTarget,
            event_name: impl Into<String>,
            callback: impl FnMut(Event) + 'static,
        ) -> Self {
            let closure = Closure::wrap(Box::new(callback) as Box<dyn FnMut(Event)>);
            let event_name = event_name.into();
            let _ = target
                .add_event_listener_with_callback(&event_name, closure.as_ref().unchecked_ref());
            Self {
                target,
                event_name,
                closure,
            }
        }
    }

    impl Drop for EventBinding {
        fn drop(&mut self) {
            let _ = self.target.remove_event_listener_with_callback(
                &self.event_name,
                self.closure.as_ref().unchecked_ref(),
            );
        }
    }

    pub struct ConditionalBinding {
        effect: Effect,
    }

    impl ConditionalBinding {
        pub fn on(parent: Node, anchor: Node, content: Node, signal: Signal<bool>) -> Self {
            let parent_for_effect = parent.clone();
            let anchor_for_effect = anchor.clone();
            let content_for_effect = content.clone();
            let effect = Effect::new(move || {
                let visible = signal.get();
                if visible {
                    if content_for_effect.parent_node().is_none() {
                        let _ = parent_for_effect
                            .insert_before(&content_for_effect, Some(&anchor_for_effect));
                    }
                } else if content_for_effect.parent_node().is_some() {
                    let _ = parent_for_effect.remove_child(&content_for_effect);
                }
            });
            Self { effect }
        }

        pub fn dispose(&mut self) {
            self.effect.dispose();
        }
    }

    impl Drop for ConditionalBinding {
        fn drop(&mut self) {
            self.effect.dispose();
        }
    }

    pub struct TextListBinding<T>
    where
        T: Clone + ToString,
    {
        effect: Effect,
        marker: std::marker::PhantomData<T>,
    }

    impl<T> TextListBinding<T>
    where
        T: Clone + ToString + 'static,
    {
        pub fn on(parent: Element, signal: Signal<Vec<T>>) -> Self {
            let parent_for_effect = parent.clone();
            let effect = Effect::new(move || {
                while let Some(child) = parent_for_effect.first_child() {
                    let _ = parent_for_effect.remove_child(&child);
                }
                for value in signal.get() {
                    let text = create_text(&value.to_string());
                    let _ = parent_for_effect.append_child(&text);
                }
            });
            Self {
                effect,
                marker: std::marker::PhantomData,
            }
        }

        pub fn dispose(&mut self) {
            self.effect.dispose();
        }
    }

    pub struct KeyedListBinding<K>
    where
        K: Eq + Hash + Clone + 'static,
    {
        effect: Effect,
        nodes: Rc<RefCell<HashMap<K, Node>>>,
    }

    impl<K> KeyedListBinding<K>
    where
        K: Eq + Hash + Clone + 'static,
    {
        pub fn on<T, F>(parent: Element, signal: Signal<Vec<(K, T)>>, mut render: F) -> Self
        where
            T: Clone + 'static,
            F: FnMut(&K, &T) -> Node + 'static,
        {
            let parent_for_effect = parent.clone();
            let nodes: Rc<RefCell<HashMap<K, Node>>> = Rc::new(RefCell::new(HashMap::new()));
            let nodes_for_effect = Rc::clone(&nodes);
            let prev_keys: Rc<RefCell<Vec<K>>> = Rc::new(RefCell::new(Vec::new()));

            let effect = Effect::new(move || {
                let items = signal.get();
                let next_keys: Vec<K> = items.iter().map(|(key, _)| key.clone()).collect();
                let plan = {
                    let prev = prev_keys.borrow();
                    plan_keyed_list_diff(&prev, &next_keys)
                };

                let mut map = nodes_for_effect.borrow_mut();
                for removed_key in &plan.removed {
                    if let Some(node) = map.remove(removed_key)
                        && node.parent_node().is_some()
                    {
                        let _ = parent_for_effect.remove_child(&node);
                    }
                }

                let mut ordered_nodes = Vec::with_capacity(items.len());
                for (op, (key, value)) in plan.operations.iter().zip(items.iter()) {
                    let node = match op {
                        KeyedOp::Reuse(k) => {
                            map.get(k).cloned().unwrap_or_else(|| render(key, value))
                        }
                        KeyedOp::Insert(_) => render(key, value),
                    };
                    map.insert(key.clone(), node.clone());
                    ordered_nodes.push(node);
                }

                let mut cursor = parent_for_effect.first_child();
                for node in &ordered_nodes {
                    if cursor.as_ref() != Some(node) {
                        let _ = parent_for_effect.insert_before(node, cursor.as_ref());
                    }
                    cursor = node.next_sibling();
                }

                *prev_keys.borrow_mut() = next_keys;
            });

            Self { effect, nodes }
        }

        pub fn node_count(&self) -> usize {
            self.nodes.borrow().len()
        }

        pub fn dispose(&mut self) {
            self.effect.dispose();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(debug_assertions)]
    #[test]
    fn reactive_trace_records_effect_runs() {
        clear_reactive_trace();
        let source = signal(0);
        let source_for_effect = source.clone();
        let _effect = Effect::new(move || {
            let _ = source_for_effect.get();
        });
        source.set(1);
        let trace = take_reactive_trace();
        assert_eq!(trace.len(), 2);
        assert!(trace[0].starts_with("effect:"));
        assert!(trace[1].starts_with("effect:"));
    }

    #[test]
    fn component_exposes_typed_props_and_events() {
        #[derive(Debug, PartialEq)]
        struct ButtonProps {
            label: &'static str,
        }

        let mut component = Component::new(ButtonProps { label: "Save" });
        let emitted = Rc::new(RefCell::new(0));
        let emitted_value = Rc::clone(&emitted);
        component.on_event("activate", move || *emitted_value.borrow_mut() += 1);
        assert_eq!(component.props().label, "Save");
        component.emit_event("activate");
        assert_eq!(*emitted.borrow(), 1);
    }

    #[test]
    fn nested_component_disposes_with_parent() {
        #[derive(Default)]
        struct ChildState {
            disposed: bool,
        }

        impl Lifecycle for ChildState {
            fn dispose(&mut self) {
                self.disposed = true;
            }

            fn is_disposed(&self) -> bool {
                self.disposed
            }
        }

        let child = Rc::new(RefCell::new(ChildState::default()));
        let child_for_lifecycle = Rc::clone(&child);

        struct ChildHandle(Rc<RefCell<ChildState>>);
        impl Lifecycle for ChildHandle {
            fn dispose(&mut self) {
                self.0.borrow_mut().disposed = true;
            }

            fn is_disposed(&self) -> bool {
                self.0.borrow().disposed
            }
        }

        let mut parent = Component::new(());
        parent.add_child(ChildHandle(child_for_lifecycle));
        <Component<()> as Lifecycle>::dispose(&mut parent);
        assert!(child.borrow().disposed);
        assert!(parent.is_disposed());
    }

    #[test]
    fn component_disposes_effects_and_cleanups() {
        let source = signal(0);
        let calls = Rc::new(RefCell::new(0));
        let calls_value = Rc::clone(&calls);
        let effect_source = source.clone();
        let cleaned = Rc::new(RefCell::new(false));
        let cleaned_value = Rc::clone(&cleaned);

        let mut component = Component::new("demo");
        component.track_effect(Effect::new(move || {
            let _ = effect_source.get();
            *calls_value.borrow_mut() += 1;
        }));
        component.add_cleanup(move || *cleaned_value.borrow_mut() = true);

        component.dispose();
        source.set(1);
        assert_eq!(*calls.borrow(), 1);
        assert!(*cleaned.borrow());
    }

    #[test]
    fn batch_deduplicates_effect_runs() {
        let source = signal(0);
        let calls = Rc::new(RefCell::new(0));
        let observed = Rc::new(RefCell::new(0));
        let calls_value = Rc::clone(&calls);
        let observed_value = Rc::clone(&observed);
        let effect_source = source.clone();
        let _effect = Effect::new(move || {
            *calls_value.borrow_mut() += 1;
            *observed_value.borrow_mut() = effect_source.get();
        });

        batch(|| {
            source.set(1);
            source.set(2);
            source.set(3);
        });
        assert_eq!(*calls.borrow(), 2);
        assert_eq!(*observed.borrow(), 3);
    }

    #[test]
    fn batch_is_nested_and_flushes_once() {
        let source = signal(0);
        let calls = Rc::new(RefCell::new(0));
        let calls_value = Rc::clone(&calls);
        let effect_source = source.clone();
        let _effect = Effect::new(move || {
            let _ = effect_source.get();
            *calls_value.borrow_mut() += 1;
        });

        batch(|| {
            batch(|| source.set(1));
            batch(|| source.set(2));
        });
        assert_eq!(*calls.borrow(), 2);
    }

    #[test]
    fn batch_preserves_first_effect_invalidation_order() {
        let first = signal(0);
        let second = signal(0);
        let order = Rc::new(RefCell::new(Vec::new()));
        let first_order = Rc::clone(&order);
        let second_order = Rc::clone(&order);
        let first_source = first.clone();
        let second_source = second.clone();
        let _first_effect = Effect::new(move || {
            let _ = first_source.get();
            first_order.borrow_mut().push("first");
        });
        let _second_effect = Effect::new(move || {
            let _ = second_source.get();
            second_order.borrow_mut().push("second");
        });

        batch(|| {
            second.set(1);
            first.set(1);
        });
        assert_eq!(
            order.borrow().as_slice(),
            ["first", "second", "second", "first"]
        );
    }

    #[test]
    fn disposed_effect_is_removed_from_batch_queue() {
        let source = signal(0);
        let calls = Rc::new(RefCell::new(0));
        let calls_value = Rc::clone(&calls);
        let effect_source = source.clone();
        let mut effect = Effect::new(move || {
            let _ = effect_source.get();
            *calls_value.borrow_mut() += 1;
        });

        batch(|| {
            source.set(1);
            effect.dispose();
        });
        assert_eq!(*calls.borrow(), 1);
    }

    #[test]
    fn signal_initial_value_and_write() {
        let count = signal(1);
        assert_eq!(count.get(), 1);
        count.set(2);
        assert_eq!(count.get(), 2);
    }

    #[test]
    fn effect_tracks_only_read_dependencies() {
        let first = signal(0);
        let second = signal(10);
        let calls = Rc::new(RefCell::new(0));
        let observed = Rc::new(RefCell::new(0));
        let effect_calls = Rc::clone(&calls);
        let effect_observed = Rc::clone(&observed);
        let observed_first = first.clone();
        let _effect = Effect::new(move || {
            *effect_calls.borrow_mut() += 1;
            *effect_observed.borrow_mut() = observed_first.get();
        });

        assert_eq!(*calls.borrow(), 1);
        second.set(11);
        assert_eq!(*calls.borrow(), 1);
        first.set(5);
        assert_eq!(*calls.borrow(), 2);
        assert_eq!(*observed.borrow(), 5);
    }

    #[test]
    fn multiple_dependents_run_independently() {
        let source = signal(0);
        let left = Rc::new(RefCell::new(0));
        let right = Rc::new(RefCell::new(0));
        let left_value = Rc::clone(&left);
        let right_value = Rc::clone(&right);
        let left_source = source.clone();
        let right_source = source.clone();
        let _left_effect = Effect::new(move || *left_value.borrow_mut() = left_source.get());
        let _right_effect = Effect::new(move || *right_value.borrow_mut() = right_source.get() * 2);

        source.set(3);
        assert_eq!(*left.borrow(), 3);
        assert_eq!(*right.borrow(), 6);
    }

    #[test]
    fn conditional_dependencies_are_removed_on_rerun() {
        let enabled = signal(true);
        let a = signal(1);
        let b = signal(10);
        let observed = Rc::new(RefCell::new(0));
        let observed_value = Rc::clone(&observed);
        let observed_enabled = enabled.clone();
        let observed_a = a.clone();
        let observed_b = b.clone();
        let _effect = Effect::new(move || {
            if observed_enabled.get() {
                *observed_value.borrow_mut() = observed_a.get();
            } else {
                *observed_value.borrow_mut() = observed_b.get();
            }
        });

        enabled.set(false);
        assert_eq!(*observed.borrow(), 10);
        a.set(2);
        assert_eq!(*observed.borrow(), 10);
        b.set(20);
        assert_eq!(*observed.borrow(), 20);
    }

    #[test]
    fn disposed_effect_does_not_run_again() {
        let source = signal(0);
        let calls = Rc::new(RefCell::new(0));
        let effect_calls = Rc::clone(&calls);
        let observed_source = source.clone();
        let mut effect = Effect::new(move || {
            let _ = observed_source.get();
            *effect_calls.borrow_mut() += 1;
        });
        assert_eq!(*calls.borrow(), 1);
        effect.dispose();
        assert!(!effect.is_active());
        source.set(1);
        assert_eq!(*calls.borrow(), 1);
    }

    #[test]
    fn update_runs_effect_after_mutation() {
        let count = signal(1);
        let observed = Rc::new(RefCell::new(0));
        let observed_value = Rc::clone(&observed);
        let observed_count = count.clone();
        let _effect = Effect::new(move || *observed_value.borrow_mut() = observed_count.get());
        count.update(|value| *value += 4);
        assert_eq!(count.get(), 5);
        assert_eq!(*observed.borrow(), 5);
    }

    #[test]
    fn reentrant_write_for_an_effect_runs_once() {
        let source = signal(0);
        let calls = Rc::new(RefCell::new(0));
        let calls_value = Rc::clone(&calls);
        let reentrant_source = source.clone();
        let _effect = Effect::new(move || {
            *calls_value.borrow_mut() += 1;
            if reentrant_source.get() == 0 {
                reentrant_source.set(1);
            }
        });
        assert_eq!(*calls.borrow(), 1);
    }

    #[test]
    fn derived_expression_tracks_sources_and_skips_unchanged_outputs() {
        let count = signal(2);
        let is_even = derived({
            let count = count.clone();
            move || count.get() % 2 == 0
        });
        let observed = Rc::new(RefCell::new(Vec::new()));
        let observed_for_effect = Rc::clone(&observed);
        let _effect = Effect::new(move || {
            observed_for_effect.borrow_mut().push(is_even.get());
        });

        count.set(4);
        count.set(5);
        assert_eq!(&*observed.borrow(), &[true, false]);
    }

    #[test]
    fn repeated_list_of_signal_dependencies_tracks_all_items() {
        let items = vec![signal(1), signal(2), signal(3)];
        let sum = Rc::new(RefCell::new(0));
        let sum_for_effect = Rc::clone(&sum);
        let items_for_effect = items.clone();
        let _effect = Effect::new(move || {
            let total: i32 = items_for_effect.iter().map(Signal::get).sum();
            *sum_for_effect.borrow_mut() = total;
        });

        assert_eq!(*sum.borrow(), 6);
        items[1].set(20);
        assert_eq!(*sum.borrow(), 24);
    }

    #[test]
    fn error_values_propagate_cleanly_through_derived_and_effect() {
        let raw_input = signal("10".to_owned());
        let parsed = derived({
            let raw_input = raw_input.clone();
            move || {
                raw_input
                    .get()
                    .parse::<i32>()
                    .map_err(|_| "invalid integer")
            }
        });
        let latest = Rc::new(RefCell::new(Ok(0)));
        let latest_for_effect = Rc::clone(&latest);
        let _effect = Effect::new(move || {
            *latest_for_effect.borrow_mut() = parsed.get();
        });

        assert_eq!(*latest.borrow(), Ok(10));
        raw_input.set("abc".to_owned());
        assert_eq!(*latest.borrow(), Err("invalid integer"));
        raw_input.set("42".to_owned());
        assert_eq!(*latest.borrow(), Ok(42));
    }

    #[test]
    fn repeated_mount_and_unmount_leaves_no_leaked_effects_or_subscriptions() {
        let baseline_owners = with_runtime(|runtime| runtime.effect_owners.len());
        let source = signal(0);
        for step in 0..1000 {
            let mut component = Component::new(step);
            let source_for_effect = source.clone();
            component.track_effect(Effect::new(move || {
                let _ = source_for_effect.get();
            }));
            component.dispose();
        }
        let after_owners = with_runtime(|runtime| runtime.effect_owners.len());
        let active_subscribers =
            with_runtime(|runtime| runtime.subscriptions.get(&source.id).map_or(0, Vec::len));
        assert_eq!(after_owners, baseline_owners);
        assert_eq!(active_subscribers, 0);
    }

    #[test]
    fn keyed_list_diff_preserves_identity_on_insert_remove_and_reorder() {
        let plan = plan_keyed_list_diff(&["a", "b", "c"], &["c", "a", "d"]);
        assert_eq!(plan.removed, vec!["b"]);
        assert_eq!(
            plan.operations,
            vec![
                KeyedOp::Reuse("c"),
                KeyedOp::Reuse("a"),
                KeyedOp::Insert("d"),
            ]
        );
    }
}
