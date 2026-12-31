//! Core building blocks for Tungsten: ECS, config, input, timing, assets.

pub mod assets;
pub mod audio;
pub mod camera;
mod canonical;
pub mod component_registry;
pub mod components;
pub mod config;
pub mod debug_draw;
pub mod display;
pub mod ecs;
pub mod floors;
pub mod input;
pub mod inspect;
pub mod lighting;
pub mod persist;
pub mod physics;
pub mod post;
pub mod rng;
pub mod save;
pub mod schedule;
pub mod script;
pub mod settings;
pub mod text;
pub mod time;
pub mod tween;
pub mod ui;
pub mod workers;

pub use assets::room::RoomLoad;
pub use assets::{
    AnimationData, AnimationRegistry, AnimationState, AssetId, AssetRegistry, AudioHandle,
    BlendMode, BoxShape, CellChange, ChangedCells, Curve, DataEntry, DataError, DataRef,
    DataRegistry, EMPTY_TILE, EmissionKind, FilterMode, FontEntry, FontFamilyEntry, FontRegistry,
    Generate, GenerateError, GeneratedRooms, Generation, InitialVelocity, LayerKind, LayerPhysics,
    Lerp, LoadedManifest, ManifestError, MapCursor, MapObject, MaterialAssetId, MaterialRegistry,
    MaterialUniformDefaults, ObjectLayer, ParticleActive, ParticleBudget, ParticleConfig,
    ParticleConfigError, ParticleConfigRegistry, ParticleEntry, ParticleMesh, ParticleMeshAssetId,
    ParticleMeshEntry, ParticleMeshRegistry, ParticleRender, PostEffectId, PostEffectRegistry,
    PrefabData, PrefabEntry, PrefabError, PrefabRegistry, PreparedPrefab, Range, ResolvedDataEntry,
    ResolvedFont, ResolvedFontFamily, ResolvedManifest, ResolvedMaterial, ResolvedParticle,
    ResolvedParticleMesh, ResolvedPrefab, ResolvedSound, ResolvedUiTheme, Room, RoomCommand,
    RoomError, RoomGenerator, RoomGenerators, RoomJournal, RoomRegistry, SceneData, SceneEntry,
    SceneError, SceneSprite, SceneTransform, SceneTween, SceneTweenChannel, SceneTweenRepeat,
    Slope, SlopeCorner, SlopeRise, SoundData, SoundEntry, SoundRegistry, SpawnedRoom, SpriteAlpha,
    SpriteAsset, SpriteAssetId, SpriteShape, StagedLoad, StagedLoadError, TextureHandle,
    TileChanges, TileDamage, TileIndex, TileProps, TilemapData, TilemapInstance, TilemapLayer,
    TilemapRegistry, Tileset, UiThemeEntry, WorldRngSeed,
};
pub use audio::{AudioBus, AudioCommand, AudioCommands, MAX_VOICES, Voice};
pub use camera::{
    CameraAim, CameraBounds, CameraController, CameraFrame, CameraRig, CameraState, FixedRig,
    FollowRig, LeadFrom, Orientation, RigBlend, RigKind, RigLead,
};
pub use component_registry::{
    CheckContext, ComponentError, ComponentRegistry, MissingAsset, PreparedComponent, SpawnContext,
};
pub use components::{
    DrawHeight, Light, LightKind, MeshParticle, ParallaxLayer, Particle, ParticleEmitter,
    ParticleEmitterState, Sprite, SpriteLayer, SpriteLayers, SpriteSquashStretch,
    SquashStretchState, SquashTrigger, Tag, Transform, ViewFocus, Visibility, frame_point,
    parallax_world_position, sprite_point, sprite_spot, sync_position_to_transform,
};
pub use config::{
    AudioConfig, Config, ConfigError, DepthSortMode, GameConfig, PostAaMode, RenderConfig,
    TimeConfig,
};
pub use debug_draw::{DEFAULT_CIRCLE_SEGMENTS, DebugCommand, DebugDraw, DebugShape};
pub use display::{
    DisplayConfig, DisplayMode, DisplayState, DisplayValidationError, MonitorInfo, Resolution,
    ScaleFactor, VideoMode, WindowSize,
};
pub use ecs::{
    Bundle, CommandBuffer, Entity, EventCursor, EventQueue, EventRead, OptionalColumn,
    PendingEntity, ShakeEvent, SquashEvent, With, Without, World, WorldCounters,
};
/// `glam`'s 2D vector, which the API takes and gives, so a game needs no `glam` of its own.
pub use floors::{
    Above, Climb, Floor, Floors, FloorsError, floor_filter, floor_of, insert_floors, set_floor,
};
pub use glam::{Vec2, vec2};
pub use input::{
    ActionMap, ActionMapError, AxisDirection, Binding, BindingDevice, GamepadAxis, GamepadButton,
    GamepadId, InputState, KeyCode, Modifiers, MouseButton, RawEvent, RawInput, RoutedInput,
    STICK_PRESS, STICK_RELEASE, ScrollDirection, StickResponse, WheelDelta,
};
pub use inspect::{InspectRegistry, Inspectable};
pub use lighting::{AmbientLight, LIGHT_CAP, MAX_LIGHT_CAP, light_at, light_level};
pub use physics::{
    Aabb, BodyKind, Collider, CollisionEvent, Contact, ContactBegan, ContactEnded, PhysicsBuffers,
    PhysicsConfig, PhysicsLayers, PhysicsMaterial, PhysicsMaterials, PhysicsPlugin, PhysicsWorkers,
    Position, PrevPosition, RigidBody, RigidBodyBundle, SensorEntered, SensorExited, Shape,
    SpatialFilter, SpatialGrid, SpatialHit, Spin, TerrainFace, Velocity, aabb_vs_aabb,
    aabb_vs_circle, circle_vs_circle, physics_prev_snapshot, physics_step, physics_sync,
};
pub use post::{
    BloomParams, ColorAdjustParams, CrtParams, CustomPost, DissolveParams, DitherMode,
    DitherParams, FadeParams, FilmGrainParams, FogParams, GlitchParams, GodRaysParams, LutParams,
    PixelOutlineParams, PostPass, PostStack, ToneMonoMode, ToneMonoParams, TonemapMode,
    TonemapParams, VignetteParams, WipeRadialParams,
};
pub use rng::{Pcg32, splitmix64};
pub use save::{SaveData, SaveId, SaveOptions, SaveRegistry, SaveSlots, SaveStamp, Saved};
pub use schedule::{Plugin, PluginSet, Schedule, ScheduleError, Stage, SystemDesc, system};
pub use settings::{FrameRateCap, Settings, UserFolder};
pub use text::{
    EllipsisAt, FontEpoch, FontFeature, FontFeatures, MeasureWidth, StyledText, TextAlign,
    TextHinting, TextLayout, TextMeasure, TextMetrics, TextNodeId, TextNodeStore, TextOverflow,
    TextSpan, TextStyle, TextWrap, WorldLabel, WorldLabels,
};
pub use time::{Time, Timer, TimerMode};
pub use tween::{
    Easing, IntSlot, ScalarSlot, Tween, TweenChannel, TweenComplete, TweenDirection, TweenRepeat,
    UniformOverrideBlock, Vec4Slot, lerp_f32, lerp_u8,
};
pub use ui::{
    PaintList, UiDebug, UiEvent, UiProperty, UiRouter, UiThemeRegistry, UiTrack, UiTree, WidgetId,
};
pub use workers::SystemWorkers;
